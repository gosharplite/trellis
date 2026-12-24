//! The test bench: a workspace, terminals with trellis in them, the stand-in `tellme` and jobs the scenario controls.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, File, Permissions};
use std::io::{Read, Write};
use std::num::NonZero;
use std::os::fd::BorrowedFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use portable_pty::{Child, CommandBuilder, MasterPty, PtySize, native_pty_system};
use rustix::process::Pid;

pub const TRELLIS: &str = env!("CARGO_BIN_EXE_trellis");
pub const ROWS: u16 = 30;
pub const COLS: u16 = 100;
const PATIENCE: Duration = Duration::from_secs(10);

/// The word that makes the test program a helper of the stand-ins instead of a runner of features.
const HELPER: &str = "standin";

/// The stand-ins are shell scripts, and two things they need are not the same in the shells of Linux and of macOS: a
/// process in a session of its own, and the time in microseconds. The test program does both for them, as
/// `$STANDIN_HELPER standin detach <program> [<argument>…]`, `$STANDIN_HELPER standin now` and
/// `$STANDIN_HELPER standin empty-output`. The bench itself uses
/// `standin limit-files <bytes> <program> [<argument>…]`. Called in any other way it returns, and the features run.
///
/// `detach` becomes the program instead of starting it, so that the process number its caller wrote down stays the
/// right one. It can therefore not be used by a shell that has job control on (`set -m`): there it would lead its
/// process group, and such a process is refused a session of its own.
pub fn helper() {
    let mut arguments = std::env::args_os().skip(1);
    if arguments.next().as_deref() != Some(std::ffi::OsStr::new(HELPER)) {
        return;
    }
    let act = arguments.next().and_then(|act| act.into_string().ok());
    match act.as_deref() {
        Some("detach") => {
            rustix::process::setsid().expect(
                "a session of its own; is job control on (`set -m`) in the shell that called?",
            );
            let mut command = Command::new(arguments.next().expect("a program"));
            panic!("{}", command.args(arguments).exec());
        }
        Some("limit-files") => {
            // It becomes the program, as `detach` does, and what the program starts has the limit too. A write that
            // would make a file longer fails, as it does on a full disk, and only with another reason.
            let bytes = arguments.next().and_then(|bytes| bytes.into_string().ok());
            let bytes = Some(bytes.expect("a limit").parse().expect("a number of bytes"));
            let limit = rustix::process::Rlimit {
                current: bytes,
                maximum: bytes,
            };
            rustix::process::setrlimit(rustix::process::Resource::Fsize, limit).expect("a limit");
            let mut command = Command::new(arguments.next().expect("a program"));
            panic!("{}", command.args(arguments).exec());
        }
        Some("now") => {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("a time after 1970");
            println!("{}", now.as_micros());
            std::process::exit(0);
        }
        Some("empty-output") => {
            // What `> /dev/stdout` does to a file on Linux, done the same way on every system: the file that is the
            // standard output is cut to nothing. A pipe cannot be cut, and says so.
            let cut = rustix::fs::ftruncate(std::io::stdout(), 0);
            std::process::exit(i32::from(cut.is_err()));
        }
        other => panic!("the stand-ins' helper does not know {other:?}"),
    }
}

/// Waits until `check` gives a value; the panic names what was awaited.
pub async fn wait<T>(what: &str, limit: Duration, mut check: impl FnMut() -> Option<T>) -> T {
    let end = Instant::now() + limit;
    loop {
        if let Some(value) = check() {
            return value;
        }
        assert!(Instant::now() < end, "waited {limit:?} for: {what}");
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
}

pub fn alive(pid: i32) -> bool {
    // A process that has ended but was not collected yet (state Z) counts as gone.
    let state = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()
        .expect("ps");
    let state = String::from_utf8_lossy(&state.stdout).trim().to_string();
    !state.is_empty() && !state.starts_with('Z')
}

/// A text of `length` characters of one byte each, in which no stretch is like the one before: a part that is
/// missing, doubled or out of place shows when two such texts are compared.
pub fn long_text(length: usize) -> String {
    (0..length)
        .map(|i| char::from(b'a' + ((i * 7 + i / 26 + i / 1000) % 26) as u8))
        .collect()
}

/// Says where two long texts differ, without printing a million characters.
pub fn assert_same_text(got: &str, wanted: &str) {
    if got == wanted {
        return;
    }
    let at = got
        .bytes()
        .zip(wanted.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or(got.len().min(wanted.len()));
    panic!(
        "the prompt has {} bytes, {} were sent; they differ from byte {at} on",
        got.len(),
        wanted.len()
    );
}

/// What a terminal does besides showing text.
#[derive(Default)]
pub struct Effects {
    pub titles: Vec<String>,
}

impl vt100::Callbacks for Effects {
    fn set_window_title(&mut self, _: &mut vt100::Screen, title: &[u8]) {
        self.titles
            .push(String::from_utf8_lossy(title).into_owned());
    }
}

type Emulator = Arc<Mutex<vt100::Parser<Effects>>>;

/// One terminal with trellis in it.
pub struct Term {
    emulator: Emulator,
    master: Option<Box<dyn MasterPty + Send>>,
    keys: Option<File>,
    child: Box<dyn Child + Send + Sync>,
    stop: Arc<AtomicBool>,
    /// While this is set nobody reads what trellis writes, as when a terminal is busy with something else.
    deaf: Arc<AtomicBool>,
    /// How many bytes a second are read of what trellis writes; 0 for as fast as they come.
    pace: Arc<AtomicUsize>,
    reader: Option<JoinHandle<()>>,
    pub pid: i32,
}

impl Term {
    fn open(line: &[OsString], env: &BTreeMap<String, String>, folder: &Path) -> Self {
        let size = PtySize {
            rows: ROWS,
            cols: COLS,
            pixel_width: 0,
            pixel_height: 0,
        };
        let pair = native_pty_system()
            .openpty(size)
            .expect("a pseudo-terminal");
        let mut command = CommandBuilder::new(&line[0]);
        command.args(&line[1..]);
        command.env_clear();
        command.env("TERM", "xterm-256color");
        command.cwd(folder);
        for (name, value) in env {
            command.env(name, value);
        }
        let child = pair.slave.spawn_command(command).expect("trellis starts");
        drop(pair.slave);
        let emulator = Arc::new(Mutex::new(vt100::Parser::new_with_callbacks(
            NonZero::new(ROWS).unwrap(),
            NonZero::new(COLS).unwrap(),
            // Room for a long reply: every line of it is looked for.
            12000,
            Effects::default(),
        )));
        let stop = Arc::new(AtomicBool::new(false));
        let deaf = Arc::new(AtomicBool::new(false));
        let pace = Arc::new(AtomicUsize::new(0));
        let mut from = pair
            .master
            .try_clone_reader()
            .expect("the terminal's output");
        let fd = pair.master.as_raw_fd().expect("a file descriptor");
        let (screen, stopped, unread) = (emulator.clone(), stop.clone(), deaf.clone());
        let slow = pace.clone();
        // The thread looks before it reads, so that closing the terminal really closes the last handle to it.
        let reader = std::thread::spawn(move || {
            let mut buffer = [0u8; 8192];
            while !stopped.load(Ordering::SeqCst) {
                if unread.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(10));
                    continue;
                }
                // SAFETY: `close` joins this thread before it drops the master that owns `fd`.
                let fd = unsafe { BorrowedFd::borrow_raw(fd) };
                let mut poll = [rustix::event::PollFd::new(
                    &fd,
                    rustix::event::PollFlags::IN,
                )];
                let pause = rustix::event::Timespec {
                    tv_sec: 0,
                    tv_nsec: 20_000_000,
                };
                if rustix::event::poll(&mut poll, Some(&pause)).unwrap_or(0) == 0 {
                    continue;
                }
                // A slow terminal takes a fiftieth of its second's share, and then rests for a fiftieth of a second.
                let share = match slow.load(Ordering::SeqCst) {
                    0 => buffer.len(),
                    pace => (pace / 50).clamp(1, buffer.len()),
                };
                match from.read(&mut buffer[..share]) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => screen.lock().unwrap().process(&buffer[..n]),
                }
                if share < buffer.len() {
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        });
        // Not the library's own writer: that one types Ctrl+D when it is dropped.
        // SAFETY: `pair.master`, which owns `fd`, is alive here.
        let keys = unsafe { BorrowedFd::borrow_raw(fd) }
            .try_clone_to_owned()
            .expect("the terminal's input");
        let pid = child.process_id().expect("a process id") as i32;
        Term {
            emulator,
            master: Some(pair.master),
            keys: Some(File::from(keys)),
            child,
            stop,
            deaf,
            pace,
            reader: Some(reader),
            pid,
        }
    }

    pub fn type_keys(&mut self, keys: &str) {
        let to = self.keys.as_mut().expect("the terminal is open");
        to.write_all(keys.as_bytes()).expect("typing");
        to.flush().expect("typing");
    }

    /// Stops, or goes on, reading what trellis writes. What it writes meanwhile waits in the terminal, as far as there
    /// is room, and then trellis has to wait.
    pub fn reads(&self, reading: bool) {
        self.deaf.store(!reading, Ordering::SeqCst);
    }

    /// Reads no more than so many bytes a second of what trellis writes, as over a slow connection; 0 for as fast as
    /// they come.
    pub fn reads_at(&self, bytes_a_second: usize) {
        self.pace.store(bytes_a_second, Ordering::SeqCst);
    }

    /// Closes the terminal as a closed window does: the last handle goes away.
    pub fn close(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(reader) = self.reader.take() {
            let _ = reader.join();
        }
        self.keys = None;
        self.master = None;
    }

    /// Everything the terminal shows, lines that have scrolled away included; a wrapped line is one line.
    pub fn text(&self) -> String {
        let mut emulator = self.emulator.lock().unwrap();
        let screen = emulator.screen_mut();
        screen.set_scrollback(usize::MAX);
        let mut above = screen.scrollback();
        let mut rows: Vec<(String, bool)> = Vec::new();
        loop {
            screen.set_scrollback(above);
            let take = if above == 0 {
                ROWS as usize
            } else {
                above.min(ROWS as usize)
            };
            let page: Vec<String> = screen.rows(0, COLS).take(take).collect();
            for (row, line) in page.into_iter().enumerate() {
                rows.push((line, screen.row_wrapped(row as u16)));
            }
            if above == 0 {
                break;
            }
            above = above.saturating_sub(ROWS as usize);
        }
        let mut text = String::new();
        for (line, wrapped) in rows {
            text.push_str(&line);
            if !wrapped {
                text.push('\n');
            }
        }
        text.trim_end().to_string()
    }

    /// The row with the cursor, and the cursor's column.
    pub fn cursor_line(&self) -> (String, u16) {
        let emulator = self.emulator.lock().unwrap();
        let (row, column) = emulator.screen().cursor_position();
        (
            emulator
                .screen()
                .rows(0, COLS)
                .nth(row as usize)
                .unwrap_or_default(),
            column,
        )
    }

    /// Whether the row with the cursor is the last one with text.
    pub fn cursor_line_is_last(&self) -> bool {
        let emulator = self.emulator.lock().unwrap();
        let (row, _) = emulator.screen().cursor_position();
        emulator
            .screen()
            .rows(0, COLS)
            .skip(row as usize + 1)
            .all(|line| line.trim().is_empty())
    }

    /// The row above the input line.
    pub fn status_line(&self) -> String {
        let emulator = self.emulator.lock().unwrap();
        let (row, _) = emulator.screen().cursor_position();
        match row {
            0 => String::new(),
            _ => emulator
                .screen()
                .rows(0, COLS)
                .nth(row as usize - 1)
                .unwrap_or_default(),
        }
    }

    pub fn titles(&self) -> Vec<String> {
        self.emulator.lock().unwrap().callbacks().titles.clone()
    }

    pub fn bracketed_paste(&self) -> bool {
        self.emulator.lock().unwrap().screen().bracketed_paste()
    }

    /// Whether the terminal reads lines and echoes, as a shell expects it.
    pub fn is_ordinary(&self) -> bool {
        let fd = self
            .master
            .as_ref()
            .and_then(|master| master.as_raw_fd())
            .expect("an open terminal");
        // SAFETY: the master that owns `fd` is borrowed for as long as `fd` is used.
        let modes = rustix::termios::tcgetattr(unsafe { BorrowedFd::borrow_raw(fd) })
            .expect("the terminal's modes");
        modes
            .local_modes
            .contains(rustix::termios::LocalModes::ICANON | rustix::termios::LocalModes::ECHO)
    }

    pub fn ended(&mut self) -> Option<u32> {
        self.child
            .try_wait()
            .expect("the state of trellis")
            .map(|status| status.exit_code())
    }
}

/// The result of a command that is not in a terminal.
#[derive(Debug, Clone)]
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// What the last command under test left behind.
#[derive(Debug, Clone)]
pub enum Last {
    Command(Output),
    Terminal,
}

#[derive(cucumber::World)]
#[world(init = Self::new)]
pub struct Bench {
    root: tempfile::TempDir,
    pub env: BTreeMap<String, String>,
    pub workspace: Option<PathBuf>,
    pub terms: Vec<Term>,
    pub last: Option<Last>,
    /// The runs recorded when the last Given step was done.
    pub before: usize,
    /// The run the scenario holds open.
    pub held: Option<usize>,
    pub took: Duration,
    pub kept: Vec<u8>,
    /// The file trellis is started from, when it is not the built one itself: a copy that a scenario can replace.
    pub program: Option<PathBuf>,
    /// How long a file may become that trellis, or anything it starts, writes.
    pub file_limit: Option<u64>,
    /// The text the scenario pasted, when it is too long to be written into a feature.
    pub pasted: String,
    commands: BTreeMap<usize, usize>,
}

impl std::fmt::Debug for Bench {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(
            f,
            "log: {:?}",
            fs::read_to_string(self.control("log")).unwrap_or_default()
        )?;
        for (n, term) in self.terms.iter().enumerate() {
            writeln!(f, "terminal {n}:\n{}\n", term.text())?;
        }
        Ok(())
    }
}

impl Bench {
    fn new() -> Self {
        let root = tempfile::tempdir().expect("a temporary folder");
        let support = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support");
        for folder in ["bin", "t", "control/runs", "control/jobs"] {
            fs::create_dir_all(root.path().join(folder)).unwrap();
        }
        std::os::unix::fs::symlink(support.join("tellme"), root.path().join("bin/tellme")).unwrap();
        let control = root.path().join("control");
        // The stand-in comes first. A `trellis` of the machine would hide whether trellis makes itself known.
        for folder in ["/usr/local/bin", "/usr/bin", "/bin"] {
            assert!(
                !Path::new(folder).join("trellis").exists(),
                "{folder} holds an installed trellis"
            );
        }
        let path = format!(
            "{}:/usr/local/bin:/usr/bin:/bin",
            root.path().join("bin").display()
        );
        let env = BTreeMap::from([
            ("PATH".to_string(), path),
            ("STANDIN_DIR".to_string(), control.display().to_string()),
            (
                "STANDIN_HELPER".to_string(),
                std::env::current_exe()
                    .expect("the path of the test program")
                    .display()
                    .to_string(),
            ),
            (
                "TMPDIR".to_string(),
                root.path().join("t").display().to_string(),
            ),
            ("LANG".to_string(), "C.UTF-8".to_string()),
        ]);
        Bench {
            root,
            env,
            workspace: None,
            terms: Vec::new(),
            last: None,
            before: 0,
            held: None,
            took: Duration::ZERO,
            kept: Vec::new(),
            program: None,
            file_limit: None,
            pasted: String::new(),
            commands: BTreeMap::new(),
        }
    }

    // ---- the workspace -------------------------------------------------------------------------------------------

    pub fn choose_workspace(&mut self, name: &str, exists: bool) {
        let path = self.root.path().join("workspaces").join(name);
        if exists {
            fs::create_dir_all(&path).unwrap();
        }
        self.env
            .insert("TELL_ME_HOME".into(), path.display().to_string());
        self.workspace = Some(path);
    }

    pub fn workspace(&self) -> &Path {
        self.workspace.as_deref().expect("a chosen workspace")
    }

    /// The file trellis keeps a job's output in.
    pub fn output_file(&self, number: u32) -> PathBuf {
        self.workspace().join(format!(".trellis/jobs/{number}.log"))
    }

    /// Lets the folder of the output files take new ones, or not.
    pub fn outputs_take_new_files(&self, take: bool) {
        let folder = self.workspace().join(".trellis/jobs");
        let mode = if take { 0o700 } else { 0o500 };
        fs::set_permissions(folder, Permissions::from_mode(mode)).expect("the folder of the jobs");
    }

    pub fn state_file(&self) -> PathBuf {
        self.workspace().join(".trellis/state.json")
    }

    pub fn state(&self) -> serde_json::Value {
        let text = fs::read(self.state_file()).expect("state.json");
        serde_json::from_slice(&text).expect("state.json holds JSON")
    }

    /// The state trellis keeps for a job, as `job_state` names it.
    pub fn job_state(&self, number: u32) -> Option<String> {
        let state = self.state();
        let jobs = state["jobs"].as_array().expect("a list of jobs");
        let job = jobs.iter().find(|job| job["number"] == number)?;
        Some(job["state"].as_str().expect("a job state").to_string())
    }

    // ---- terminals -----------------------------------------------------------------------------------------------

    pub fn start_trellis(&mut self) {
        let folder = self.root.path().to_path_buf();
        let program = self
            .program
            .clone()
            .unwrap_or_else(|| PathBuf::from(TRELLIS));
        let mut line = vec![program.into_os_string()];
        if let Some(bytes) = self.file_limit {
            let helper = std::env::current_exe().expect("the path of the test program");
            let limited = [HELPER, "limit-files", &bytes.to_string()].map(OsString::from);
            line.splice(0..0, std::iter::once(helper.into()).chain(limited));
        }
        self.terms.push(Term::open(&line, &self.env, &folder));
        self.last = Some(Last::Terminal);
    }

    pub fn term(&mut self) -> &mut Term {
        self.terms.last_mut().expect("a terminal")
    }

    pub async fn screen_shows(&mut self, text: &str) {
        let term = self.term();
        wait(&format!("the screen to show {text:?}"), PATIENCE, || {
            term.text().contains(text).then_some(())
        })
        .await;
    }

    pub async fn status_shows(&mut self, text: &str) {
        let term = self.term();
        let what = format!("the status line to show {text:?}");
        wait(&what, PATIENCE, || {
            term.status_line().contains(text).then_some(())
        })
        .await;
    }

    pub async fn open_conversation(&mut self, workspace: &str) {
        if self.workspace.is_none() {
            self.choose_workspace(workspace, true);
        }
        self.start_trellis();
        self.status_shows("ready").await;
    }

    pub async fn ensure_conversation(&mut self) {
        if self.terms.is_empty() {
            self.open_conversation("garden").await;
        }
    }

    pub async fn send(&mut self, prompt: &str) {
        self.term().type_keys(prompt);
        self.input_holds(prompt).await;
        self.term().type_keys("\r");
        self.input_holds("").await;
    }

    pub async fn input_holds(&mut self, text: &str) {
        let term = self.term();
        let line = format!("› {text}");
        wait(
            &format!("the input line to hold {text:?}"),
            PATIENCE,
            || {
                let (shown, column) = term.cursor_line();
                let width: u16 = line
                    .chars()
                    .map(|c| if c.is_ascii() || c == '›' { 1 } else { 2 })
                    .sum();
                (shown.trim_end() == line.trim_end() && column == width).then_some(())
            },
        )
        .await;
    }

    pub async fn terminal_ends(&mut self, limit: Duration) -> u32 {
        let term = self.term();
        wait("trellis to end", limit, || term.ended()).await
    }

    pub async fn close_terminal(&mut self) {
        self.term().close();
        self.terminal_ends(Duration::from_secs(5)).await;
        self.held = None;
    }

    // ---- the stand-in --------------------------------------------------------------------------------------------

    pub fn control(&self, name: &str) -> PathBuf {
        self.root.path().join("control").join(name)
    }

    pub fn run_file(&self, run: usize, name: &str) -> PathBuf {
        self.control("runs").join(run.to_string()).join(name)
    }

    fn log(&self) -> Vec<(String, usize)> {
        let log = fs::read_to_string(self.control("log")).unwrap_or_default();
        log.lines()
            .map(|line| {
                let (what, run) = line.split_once(' ').expect("a line of the record");
                (what.to_string(), run.parse().expect("a run"))
            })
            .collect()
    }

    pub fn started(&self) -> usize {
        self.log()
            .iter()
            .filter(|(what, _)| what == "start")
            .count()
    }

    pub fn has_ended(&self, run: usize) -> bool {
        self.log().contains(&("end".to_string(), run))
    }

    pub fn prompt(&self, run: usize) -> String {
        fs::read_to_string(self.run_file(run, "prompt")).expect("a recorded prompt")
    }

    /// The command line of a run's process, as every user of the machine can read it.
    pub fn command_line(&self, run: usize) -> String {
        let pid = fs::read_to_string(self.run_file(run, "pid")).expect("a recorded process");
        let listing = Command::new("ps")
            .args(["-ww", "-o", "args=", "-p", pid.trim()])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&listing.stdout).trim().to_string()
    }

    /// No call of `tellme` was another than the one agreed.
    pub fn assert_calls(&self) {
        let refused = fs::read_to_string(self.control("refused")).unwrap_or_default();
        assert_eq!(refused, "", "tellme was called in another way");
    }

    /// Every run started only after the one before had ended.
    pub fn assert_no_overlap(&self) {
        let mut open = None;
        for (what, run) in self.log() {
            match what.as_str() {
                "start" => {
                    assert_eq!(
                        open, None,
                        "run {run} started while run {open:?} was going on"
                    );
                    open = Some(run);
                }
                _ => open = None,
            }
        }
    }

    pub async fn run_ends(&self, run: usize) {
        wait(&format!("run {run} to end"), PATIENCE, || {
            self.has_ended(run).then_some(())
        })
        .await;
    }

    pub fn next_run_does(&self, script: &str) {
        fs::write(self.control("next"), script).unwrap();
    }

    pub fn hold_next_run(&self) {
        fs::write(self.control("hold"), "").unwrap();
    }

    pub async fn run_is_held(&mut self, run: usize) {
        wait(&format!("run {run} to start"), PATIENCE, || {
            (self.started() >= run).then_some(())
        })
        .await;
        self.held = Some(run);
        self.status_shows("turn running").await;
    }

    pub async fn hold_turn(&mut self, prompt: &str) {
        self.hold_next_run();
        let run = self.started() + 1;
        self.send(prompt).await;
        self.run_is_held(run).await;
    }

    pub fn release(&mut self) -> usize {
        let run = self.held.take().expect("a held run");
        fs::write(self.run_file(run, "release"), "").unwrap();
        run
    }

    /// Runs a shell script as the agent's command inside the held run.
    pub async fn agent_runs(&mut self, script: &str) -> Output {
        let run = self.held.expect("a held run");
        let k = self
            .commands
            .entry(run)
            .and_modify(|k| *k += 1)
            .or_insert(1);
        let k = *k;
        fs::write(self.run_file(run, "script.tmp"), script).unwrap();
        fs::rename(
            self.run_file(run, "script.tmp"),
            self.run_file(run, &format!("cmd-{k}")),
        )
        .unwrap();
        let read = |name: &str| fs::read_to_string(self.run_file(run, &format!("{name}-{k}"))).ok();
        let code = wait("the agent's command to return", PATIENCE, || read("code")).await;
        let took = read("took")
            .expect("the time it took")
            .trim()
            .parse()
            .unwrap();
        let output = Output {
            code: code.trim().parse().unwrap(),
            stdout: read("out").unwrap_or_default(),
            stderr: read("err").unwrap_or_default(),
        };
        self.took = Duration::from_micros(took);
        output
    }

    // ---- jobs ----------------------------------------------------------------------------------------------------

    pub fn job_command(&self, number: u32) -> String {
        format!("{}/tests/support/job {number}", env!("CARGO_MANIFEST_DIR"))
    }

    pub fn job_file(&self, number: u32, name: &str) -> PathBuf {
        self.control("jobs").join(number.to_string()).join(name)
    }

    pub async fn job_pid(&self, number: u32) -> i32 {
        let file = self.job_file(number, "pid");
        let what = format!("job {number} to run");
        wait(&what, PATIENCE, || {
            fs::read_to_string(&file).ok()?.trim().parse().ok()
        })
        .await
    }

    /// Lets the agent start job `number` inside the held run.
    pub async fn agent_starts_job(&mut self, number: u32) -> Output {
        let command = format!("trellis bg {}", self.job_command(number));
        let output = self.agent_runs(&command).await;
        self.last = Some(Last::Command(output.clone()));
        output
    }

    pub async fn job_is_running(&mut self, number: u32) {
        self.ensure_conversation().await;
        self.hold_turn(&format!("start job {number}")).await;
        let output = self.agent_starts_job(number).await;
        assert_eq!(
            output.stdout.trim(),
            format!("job {number} started"),
            "{}",
            output.stderr
        );
        assert!(
            alive(self.job_pid(number).await),
            "job {number} is not running"
        );
        let run = self.release();
        self.run_ends(run).await;
        self.status_shows("ready").await;
    }

    pub fn job_does(&self, number: u32, script: &str) {
        fs::create_dir_all(self.job_file(number, "")).unwrap();
        fs::write(self.job_file(number, "do.tmp"), script).unwrap();
        fs::rename(self.job_file(number, "do.tmp"), self.job_file(number, "do")).unwrap();
    }

    /// Ends a running job and holds the turn for its report open.
    pub async fn report_turn_is_held(&mut self, number: u32) {
        self.hold_next_run();
        let run = self.started() + 1;
        self.job_does(number, "exit 0");
        self.run_is_held(run).await;
        assert!(is_report(&self.prompt(run), number));
    }

    pub async fn job_is_gone(&self, number: u32) {
        let pid = self.job_pid(number).await;
        wait(&format!("job {number} to be gone"), PATIENCE, || {
            (!alive(pid)).then_some(())
        })
        .await;
    }

    /// The processes that copy the output of a job into its file.
    pub fn copying(&self, number: u32) -> Vec<Pid> {
        let file = self.output_file(number).display().to_string();
        let listing = Command::new("ps")
            .args(["-ww", "-A", "-o", "pid=,args="])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter(|line| line.contains("copy-output") && line.contains(&file))
            .map(|line| line.split_whitespace().next().expect("a process number"))
            .map(|pid| Pid::from_raw(pid.parse().expect("a process number")).expect("not 0"))
            .collect()
    }

    /// The wake prompt of a job, once its run is recorded.
    pub async fn report(&self, number: u32) -> String {
        self.report_within(number, PATIENCE).await
    }

    pub async fn report_within(&self, number: u32, limit: Duration) -> String {
        wait(&format!("the report of job {number}"), limit, || {
            (self.before + 1..=self.started())
                .map(|run| self.prompt(run))
                .find(|prompt| is_report(prompt, number))
        })
        .await
    }

    /// Runs trellis outside a terminal and outside any turn.
    pub async fn run_outside(&mut self, arguments: &[&str]) {
        let mut command = Command::new(TRELLIS);
        command
            .args(arguments)
            .env_clear()
            .envs(&self.env)
            .current_dir(self.root.path());
        command
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        // SAFETY: `setsid` may be called between fork and exec. It takes the terminal of the test run away.
        unsafe { command.pre_exec(|| Ok(rustix::process::setsid().map(drop)?)) };
        let mut child = command.spawn().expect("trellis runs");
        let end = Instant::now() + PATIENCE;
        while child.try_wait().unwrap().is_none() {
            if Instant::now() > end {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("trellis did not end");
            }
            tokio::time::sleep(Duration::from_millis(15)).await;
        }
        let output = child.wait_with_output().unwrap();
        self.last = Some(Last::Command(Output {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }));
    }

    pub fn recorded_pids(&self) -> Vec<i32> {
        let mut pids: Vec<i32> = self.terms.iter().map(|term| term.pid).collect();
        for folder in ["runs", "jobs"] {
            for entry in fs::read_dir(self.control(folder)).unwrap().flatten() {
                for file in ["pid", "left"] {
                    if let Ok(pid) = fs::read_to_string(entry.path().join(file)) {
                        pids.extend(
                            pid.split_whitespace()
                                .map(|pid| pid.parse::<i32>().unwrap()),
                        );
                    }
                }
            }
        }
        pids
    }

    /// A place in the scenario's own folder for a copy of the built program.
    pub fn own_program(&self) -> PathBuf {
        self.root.path().join("installed/trellis")
    }

    /// Marks the end of the arrangement: later runs are "further turns".
    pub fn arranged(&mut self) {
        self.before = self.started();
    }
}

impl Drop for Bench {
    /// Nothing a scenario started may outlive it, whatever trellis did.
    fn drop(&mut self) {
        for term in &mut self.terms {
            term.close();
        }
        let end = Instant::now() + Duration::from_secs(3);
        while Instant::now() < end && self.terms.iter_mut().any(|term| term.ended().is_none()) {
            std::thread::sleep(Duration::from_millis(10));
        }
        for pid in self.recorded_pids() {
            if let Some(pid) = Pid::from_raw(pid) {
                let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
            }
        }
        // Closed, the folder could not be emptied, and would stay on the machine.
        if self.workspace.is_some() && self.output_file(1).exists() {
            self.outputs_take_new_files(true);
        }
        for term in &mut self.terms {
            let _ = term.child.wait();
        }
    }
}

pub fn is_report(prompt: &str, number: u32) -> bool {
    prompt
        .lines()
        .next()
        .is_some_and(|line| line.contains(&format!("Report of job {number} ")))
}
