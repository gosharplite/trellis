//! Starting and ending turns and jobs.

use std::ffi::OsString;
use std::fs;
use std::io::{BufRead, BufReader, ErrorKind, PipeReader, Read, Write};
use std::os::fd::{AsFd, OwnedFd};
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc::{
    Receiver, RecvTimeoutError, Sender, SyncSender, TrySendError, channel, sync_channel,
};
use std::thread;
use std::time::{Duration, Instant};

use rustix::event::{PollFd, PollFlags, Timespec};
use rustix::process::{
    Pid, Signal, WaitId, WaitIdOptions, getpgrp, getsid, kill_process_group, setsid,
    test_kill_process_group, waitid,
};

use crate::app::Event;
use crate::bg::Request;

/// After a turn has ended its output is read on until nothing has come for this long ...
const LAST_OUTPUT: Duration = Duration::from_millis(500);

/// ... but no longer than this: a process the turn left behind may go on writing. The unit tests wait for this limit
/// more than once and have a shorter one; the scenarios run the program with the real one.
const LAST_OUTPUT_LIMIT: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 5 });

/// The most `tellme` reads of a prompt on its standard input, in bytes. What comes after is dropped by it without a
/// word, so a longer prompt is never given to it.
pub const PROMPT_LIMIT: usize = 1 << 20;

/// How many lines of a turn may wait for the loop. The limit slows a turn that writes faster than the screen shows, so
/// that keys and the end of the terminal never wait behind more than this.
const WAITING_LINES: usize = 256;

/// A line longer than this is passed on in parts.
const LONGEST_LINE: u64 = 64 * 1024;

/// How long after the end of a job its copying process is given to end too, before the size of the log is asked instead.
const COPYING_ENDS: Duration = Duration::from_millis(100);

/// The longest the end of a job waits for word of its last output. What is still on its way then is no more than a pipe
/// holds, and a disk that works takes that in no time. The unit tests wait for this limit and have a shorter one.
const LAST_COPY_LIMIT: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });

/// How long the groups of what is running have before the groups made by their children are asked to end too. `tellme`
/// ends the commands it runs by itself, and notes them in its history.
const OWN_CLEANING: Duration = Duration::from_millis(300);

/// A child with a session of its own, and in it a process group of its own.
///
/// A session of its own has no terminal: a program that wants to ask something there is told so at once, instead of
/// being suspended for ever. And whatever the child starts can be found by the session, in whichever group it is.
///
/// Its waiting thread only watches; the process is collected by the loop. Until then its number cannot be given to
/// another process, so a signal to the group never hits a stranger.
pub struct Group {
    child: Child,
}

impl Group {
    fn spawn(command: &mut Command, input: Stdio) -> Result<Self, String> {
        let program = command.get_program().to_string_lossy().into_owned();
        // SAFETY: `setsid` may be called between fork and exec: it is a bare system call and touches no memory.
        unsafe { command.pre_exec(|| Ok(setsid().map(drop)?)) };
        let child = command.stdin(input).spawn();
        child
            .map(|child| Group { child })
            .map_err(|error| format!("cannot start {program}: {error}"))
    }

    fn pid(&self) -> Pid {
        Pid::from_child(&self.child)
    }

    /// The number of the child, of its session and of its group.
    fn number(&self) -> i32 {
        self.pid().as_raw_nonzero().get()
    }

    pub fn signal(&self, signal: Signal) {
        let _ = kill_process_group(self.pid(), signal);
    }

    /// How the child ended, when it has.
    pub fn ended(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }

    /// Collects a child that has ended.
    pub fn collect(&mut self) -> ExitStatus {
        self.child.wait().expect("a child can be waited for")
    }
}

/// Waits for the end of a child and leaves it to be collected.
fn watch(pid: Pid) {
    while let Err(rustix::io::Errno::INTR) = waitid(
        WaitId::Pid(pid),
        WaitIdOptions::EXITED | WaitIdOptions::NOWAIT,
    ) {}
}

/// Runs a prompt as one turn: `tellme` with the environment of trellis and `extra`, its output sent line by line.
/// The prompt goes to its standard input, never into its arguments: there it would be limited to what one argument may
/// hold, and every user of the machine could read it in the list of processes.
/// The receiver is to be read once for every line that has been shown.
pub fn start_turn(
    id: u64,
    prompt: &str,
    extra: &[(&str, OsString)],
    events: &Sender<Event>,
) -> Result<(Group, Receiver<()>), String> {
    let mut command = Command::new("tellme");
    command
        .arg("-r")
        .envs(extra.iter().map(|(name, value)| (name, value)));
    let mut group = Group::spawn(
        command.stdout(Stdio::piped()).stderr(Stdio::piped()),
        Stdio::piped(),
    )?;
    // Written by a thread of its own: a pipe takes little before its reader has to read, and the loop must not wait
    // for that. The end of the writing closes the pipe, which is how `tellme` knows the prompt is whole. A `tellme`
    // that has ended before it read everything gives an error here, and its end is what the loop acts on.
    let mut input = group.child.stdin.take().expect("a pipe");
    let text = prompt.to_owned();
    thread::spawn(move || {
        let _ = input.write_all(text.as_bytes());
    });
    let (open, closed) = channel::<()>();
    let reading = Arc::new(Reading::default());
    let (room, shown) = sync_channel(WAITING_LINES);
    let reply = group.child.stdout.take().expect("a pipe");
    let progress = group.child.stderr.take().expect("a pipe");
    let pipes = [Pipe::of(&reply), Pipe::of(&progress)];
    read_lines(
        reply,
        events.clone(),
        (
            open.clone(),
            reading.clone(),
            room.clone(),
            pipes[0].clone(),
        ),
        move |line| Event::Reply { turn: id, line },
    );
    read_lines(
        progress,
        events.clone(),
        (open, reading.clone(), room, pipes[1].clone()),
        move |line| Event::Progress { turn: id, line },
    );
    let (pid, events) = (group.pid(), events.clone());
    thread::spawn(move || {
        watch(pid);
        // What the turn itself wrote is known now: what its readers have taken out of the two pipes, and what the
        // pipes still hold. All of that is shown, however long it takes. The limit is for what comes after it, from
        // a process the turn left behind.
        let owed = pipes.each_ref().map(|pipe| pipe.owed());
        let own_output_through = || {
            pipes
                .iter()
                .zip(&owed)
                .all(|(pipe, owed)| pipe.passed() >= *owed)
        };
        let mut end = None;
        let mut seen = reading.lines.load(Ordering::SeqCst);
        // Nothing is ever sent: the channel closes when both readers have reached the end.
        while closed.recv_timeout(LAST_OUTPUT) == Err(RecvTimeoutError::Timeout) {
            // In this order: a reader raises `lines` before it stops being held back, so a reader that has just got
            // room is seen by one of the two.
            let held_back = reading.held_back.load(Ordering::SeqCst) > 0;
            let now = reading.lines.load(Ordering::SeqCst);
            // No line was passed on, and no reader has one that waits for room: silence. Whoever still holds the
            // pipes open writes nothing.
            let moved = now != seen;
            if !moved && !held_back {
                break;
            }
            seen = now;
            if !own_output_through() {
                continue;
            }
            // From here on it is somebody else's output, and the limit is for that. A reader that is held back while
            // no line is passed on has lines and a screen that takes none: that time is the screen's and is not
            // counted.
            let limit = end.get_or_insert_with(|| Instant::now() + LAST_OUTPUT_LIMIT);
            if !moved {
                *limit += LAST_OUTPUT;
            } else if Instant::now() > *limit {
                break;
            }
        }
        let _ = events.send(Event::TurnEnded { turn: id });
    });
    Ok((group, shown))
}

/// Runs what a caller wants in the background, all of its output going to `log`.
pub fn start_job(
    number: u32,
    request: &Request,
    log: &Path,
    events: &Sender<Event>,
) -> Result<Group, String> {
    // One argument is a line for the shell, unless it is no more than a program's name; several are a program and its
    // arguments.
    let mut command = match &request.command[..] {
        [line]
            if !line
                .to_string_lossy()
                .chars()
                .all(|c| is_plain(c) && c != '=') =>
        {
            let mut shell = Command::new("sh");
            shell.arg("-c").arg(line);
            shell
        }
        words => {
            let mut program = Command::new(&words[0]);
            program.args(&words[1..]);
            program
        }
    };
    command.env_clear().envs(
        request
            .environment
            .iter()
            .map(|(name, value)| (name, value)),
    );
    // The job does not get the file itself: a job that opens its standard output again by name, as a shell does for
    // `> /dev/stderr`, would empty it. It gets a pipe, which cannot be emptied or cut. What comes out of the pipe is
    // copied into the file by a process of its own, not by this one: when trellis is killed the job goes on, and so
    // does the copying.
    let (output, input) =
        std::io::pipe().map_err(|error| format!("no pipe for the job's output: {error}"))?;
    let errors = input
        .try_clone()
        .map_err(|error| format!("the pipe for the job's output cannot be used: {error}"))?;
    let pipe = Pipe::of(&output);
    let mut copying = copy_to_log(output, log)?;
    let group = Group::spawn(
        command
            .current_dir(&request.folder)
            .stdout(input)
            .stderr(errors),
        Stdio::null(),
    );
    // The last writing ends of this process: without this the pipe would never be at its end.
    drop(command);
    let group = match group {
        Ok(group) => group,
        Err(error) => {
            // There is no job, and the next one gets its number: what the copying still has to say is about nothing.
            // It ends by itself and only has to be collected.
            thread::spawn(move || copying.wait());
            return Err(error);
        }
    };
    let tell = {
        let events = events.clone();
        move |missing| {
            let _ = events.send(Event::JobOutput { number, missing });
        }
    };
    let settled = listen(copying, pipe.clone(), tell.clone());
    let (pid, events, log) = (group.pid(), events.clone(), log.to_path_buf());
    thread::spawn(move || {
        watch(pid);
        // The end of the job is told when what it wrote is in its file: the report is made from that file. What it
        // wrote is what the file holds and what is still in the pipe; a moment later both are asked again, because a
        // byte on its way from the one to the other is in neither.
        let size = || fs::metadata(&log).map_or(0, |file| file.len());
        let once = size() + pipe.waiting();
        thread::sleep(Duration::from_millis(5));
        let owed = once.max(size() + pipe.waiting());
        // As long as nobody else can write, the copying is about to end, and its end is the better answer.
        let all_there = || pipe.has_writers() && size() >= owed;
        await_output(&settled, all_there, tell);
        let _ = events.send(Event::JobEnded { number });
    });
    Ok(group)
}

/// Called at the end of a job: waits until it is known what has become of its last output. When nothing answers in time,
/// `tell` gets that as the reason for missing output.
///
/// As a rule the copying process ends right after the job, because nobody can write any more: `settled` closes. It has
/// something in it when that process has said that output is lost. When something that the job left behind keeps the
/// pipe open, the size of the log answers: `all_there` says whether the log is as long as it is to be.
fn await_output(
    settled: &Receiver<()>,
    all_there: impl Fn() -> bool,
    tell: impl Fn(Option<String>),
) {
    let ended = Instant::now();
    while settled.recv_timeout(Duration::from_millis(10)) == Err(RecvTimeoutError::Timeout) {
        if ended.elapsed() >= COPYING_ENDS && all_there() {
            return;
        }
        if ended.elapsed() >= LAST_COPY_LIMIT {
            let limit = LAST_COPY_LIMIT.as_secs();
            return tell(Some(format!(
                "the last of it was not there {limit} seconds after the job had ended"
            )));
        }
    }
}

/// Whether a character means nothing special to a shell.
fn is_plain(c: char) -> bool {
    c.is_alphanumeric() || "_-+=:,./@%".contains(c)
}

/// A command as it could be typed: words with other than plain characters are quoted.
pub fn command_line(words: &[OsString]) -> String {
    if let [line] = words {
        return line.to_string_lossy().into_owned();
    }
    let quoted = words.iter().map(|word| match word.to_string_lossy() {
        word if !word.is_empty() && word.chars().all(is_plain) => word.into_owned(),
        word => format!("'{}'", word.replace('\'', r"'\''")),
    });
    quoted.collect::<Vec<_>>().join(" ")
}

/// What the readers of a turn tell the thread that decides when the turn's output is over.
#[derive(Default)]
struct Reading {
    /// Lines passed on, by both readers.
    lines: AtomicUsize,
    /// Readers that stand still because all places for waiting lines are taken: they have output, and nowhere to put
    /// it.
    held_back: AtomicUsize,
}

/// One of the two pipes of a turn, counted in bytes.
struct Pipe {
    /// A second handle to the reading end, to ask how much the pipe holds, and to empty it when nobody else does.
    end: Option<OwnedFd>,
    /// Taken out of the pipe by its reader.
    taken: AtomicU64,
    /// Passed on as lines.
    passed: AtomicU64,
}

impl Pipe {
    fn of(end: &impl AsFd) -> Arc<Self> {
        Arc::new(Pipe {
            end: end.as_fd().try_clone_to_owned().ok(),
            taken: AtomicU64::new(0),
            passed: AtomicU64::new(0),
        })
    }

    /// How much is in the pipe and not yet taken. Unknown counts as nothing.
    fn waiting(&self) -> u64 {
        self.end
            .as_ref()
            .and_then(|end| rustix::io::ioctl_fionread(end).ok())
            .unwrap_or(0)
    }

    /// Whether anybody can still write into the pipe. Unknown counts as yes.
    fn has_writers(&self) -> bool {
        let Some(end) = &self.end else {
            return true;
        };
        let mut poll = [PollFd::new(end, PollFlags::IN)];
        let asked = rustix::event::poll(&mut poll, Some(&Timespec::default()));
        asked.is_err() || !poll[0].revents().contains(PollFlags::HUP)
    }

    /// Reads what still comes out of the pipe, to its end, and drops it.
    fn drain(&self) {
        if let Some(Ok(end)) = self.end.as_ref().map(OwnedFd::try_clone) {
            let _ = std::io::copy(&mut PipeReader::from(end), &mut std::io::sink());
        }
    }

    fn taken(&self) -> u64 {
        self.taken.load(Ordering::SeqCst)
    }

    /// How much has been written into the pipe so far, asked when its writer has ended: what was taken out of it and
    /// what it still holds.
    ///
    /// A byte can be counted twice: it is in the pipe when that is asked, and taken when that is read. Too much does
    /// no harm - whoever waits for it also ends when nothing more comes. A byte can also be missed, for a moment: the
    /// system has handed it to the reader, and the reader has not counted it yet. So it is asked twice, a moment
    /// apart, and the larger answer holds.
    fn owed(&self) -> u64 {
        let once = self.waiting() + self.taken();
        thread::sleep(Duration::from_millis(5));
        once.max(self.waiting() + self.taken())
    }

    fn passed(&self) -> u64 {
        self.passed.load(Ordering::SeqCst)
    }
}

/// Counts what is read out of a pipe.
struct Counted<R> {
    from: R,
    pipe: Arc<Pipe>,
}

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let read = self.from.read(buffer)?;
        self.pipe.taken.fetch_add(read as u64, Ordering::SeqCst);
        Ok(read)
    }
}

/// The argument that makes trellis the copier of one job's output: `trellis copy-output <file>`.
pub const COPY: &str = "copy-output";

/// Starts the process that copies what a job writes into its file, for as long as anything can write into the pipe:
/// the job itself, and what it leaves behind. It has a session of its own and is not among what trellis ends: it ends
/// by itself when nobody can write any more, and it outlives trellis, whether that is killed or ends: what a job
/// wrote last still reaches its file. What it has to say is heard by `listen`.
fn copy_to_log(from: impl Into<Stdio>, log: &Path) -> Result<Child, String> {
    let mut command = Command::new(this_program()?);
    command
        .arg(COPY)
        .arg(log)
        .stdin(from)
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // SAFETY: `setsid` may be called between fork and exec: it is a bare system call and touches no memory.
    unsafe { command.pre_exec(|| Ok(setsid().map(drop)?)) };
    command
        .spawn()
        .map_err(|error| format!("the job's output cannot be kept: {error}"))
}

/// How a line begins with which the copying process says why output is lost. Other lines are not its own: the system can
/// write a warning there at the start of every program.
const LOST: &str = "lost: ";

/// Hears from the process that copies a job's output what becomes of it, and passes that on to `tell`: why not all of it
/// is in the log, or nothing when all of it is. The process says on its standard error that something is lost, as soon as
/// it is. When it has said nothing and does not end well, how it ended is the reason, with whatever words there were.
///
/// When something is lost the receiver gets a sign, and when the process has ended the receiver closes, each time after
/// `tell` was called.
///
/// When the process has not ended well, the job may still be running, and nobody else reads what it writes. That is read
/// from `pipe` here and dropped: a full pipe would hold the job up for ever.
fn listen(
    mut copying: Child,
    pipe: Arc<Pipe>,
    tell: impl Fn(Option<String>) + Send + 'static,
) -> Receiver<()> {
    let (sign, settled) = channel();
    let lines = BufReader::new(copying.stderr.take().expect("a pipe")).split(b'\n');
    thread::spawn(move || {
        let lost = |reason: String| {
            tell(Some(reason));
            let _ = sign.send(());
        };
        let mut told = false;
        let mut other = None;
        for line in lines.map_while(Result::ok) {
            let line = String::from_utf8_lossy(&line);
            match line.strip_prefix(LOST) {
                Some(reason) if !told => {
                    told = true;
                    lost(reason.to_string());
                }
                None if !line.trim().is_empty() => {
                    other.get_or_insert_with(|| line.trim().to_string());
                }
                _ => {}
            }
        }
        let status = copying.wait().expect("a child can be waited for");
        if status.success() {
            return tell(None);
        }
        if !told {
            let words = other.map_or(String::new(), |words| format!(", saying: {words}"));
            lost(format!("the copying of it ended early: {status}{words}"));
        }
        pipe.drain();
    });
    settled
}

/// The program that is running, to start it once more. Not by the name it was started from where the system has
/// something better: when a new trellis has been installed over the old file, that name leads nowhere, or to the new
/// one, and a trellis that is still running could start no job any more.
fn this_program() -> Result<PathBuf, String> {
    let running = Path::new("/proc/self/exe");
    if cfg!(target_os = "linux") && running.exists() {
        return Ok(running.to_path_buf());
    }
    std::env::current_exe().map_err(|error| format!("the job's output cannot be kept: {error}"))
}

/// The file beside a job's output file that says that not all of the output is in it, and why.
pub fn incomplete_mark(log: &Path) -> PathBuf {
    let mut name = log.as_os_str().to_owned();
    name.push(".incomplete");
    PathBuf::from(name)
}

/// What `trellis copy-output <file>` does: everything from standard input goes to the end of the file. When something
/// cannot be written, standard error says why at once, and the reading goes on.
///
/// This meaning is not to be changed. Where a running trellis can start itself only by its name (`this_program`), that is
/// the program that was installed over it, and one version has its output copied by another.
pub fn copy_output(log: &Path) -> Result<(), String> {
    // A file that may not grow any more is told by a signal that would end this process, and with it the job at its
    // next write. Taken, it becomes an error of the write like any other.
    let _ = signal_hook::flag::register(
        signal_hook::consts::SIGXFSZ,
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    // Asked to end together with everything else, as at a logout, it still has the last words of the job to copy. It
    // ends by itself when nobody can write any more.
    for signal in [
        signal_hook::consts::SIGHUP,
        signal_hook::consts::SIGINT,
        signal_hook::consts::SIGTERM,
    ] {
        let _ = signal_hook::flag::register(
            signal,
            Arc::new(std::sync::atomic::AtomicBool::new(false)),
        );
    }
    copy_into(std::io::stdin().lock(), log, |reason| {
        // The trellis that listened may be gone. The job goes on, and so does the copying.
        let _ = writeln!(std::io::stderr(), "{LOST}{reason}");
    })
}

/// Copies `from` to the end of the file, to the end of `from`. It never stops reading, also when the file cannot be
/// opened or written: the job must not be held up by that, nor ended by a pipe that nobody reads. What could not be
/// written is lost. `tell` gets the reason at once, for the trellis that is running; the mark beside the file is for one
/// that comes later.
fn copy_into(mut from: impl Read, log: &Path, tell: impl Fn(&str)) -> Result<(), String> {
    let mut failed = None;
    let mut fail = |error: std::io::Error| {
        tell(&error.to_string());
        // A log that is gone was taken away, and trellis does that itself when it could not start the job. No mark
        // then: the number goes to the next job, and the mark would speak of that one.
        if error.kind() != ErrorKind::NotFound {
            let _ = fs::write(incomplete_mark(log), format!("{error}\n"));
        }
        failed = Some(error);
    };
    let mut file = match fs::OpenOptions::new().append(true).open(log) {
        Ok(file) => Some(file),
        Err(error) => {
            fail(error);
            None
        }
    };
    let mut buffer = [0u8; 8192];
    loop {
        match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                if let Some(open) = &mut file
                    && let Err(error) = open.write_all(&buffer[..read])
                {
                    fail(error);
                    file = None;
                }
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => {
                fail(error);
                break;
            }
        }
    }
    failed.map_or(Ok(()), |error| Err(format!("{}: {error}", log.display())))
}

fn read_lines(
    from: impl Read + Send + 'static,
    events: Sender<Event>,
    (open, reading, room, pipe): (Sender<()>, Arc<Reading>, SyncSender<()>, Arc<Pipe>),
    event: impl Fn(String) -> Event + Send + 'static,
) {
    thread::spawn(move || {
        let mut from = BufReader::new(Counted {
            from,
            pipe: pipe.clone(),
        });
        let mut line = Vec::new();
        while (&mut from)
            .take(LONGEST_LINE)
            .read_until(b'\n', &mut line)
            .is_ok_and(|read| read > 0)
        {
            // Without a turn that wants them, lines are read and dropped, so that their writer does not get stuck.
            let (wanted, held_back) = wait_for_room(&room, &reading.held_back);
            if wanted {
                let text = String::from_utf8_lossy(&line);
                let _ = events.send(event(text.trim_end_matches(['\n', '\r']).to_string()));
            }
            pipe.passed.fetch_add(line.len() as u64, Ordering::SeqCst);
            reading.lines.fetch_add(1, Ordering::SeqCst);
            // Only now: whoever looks sees either a reader that is held back or a line that was passed on.
            if held_back {
                reading.held_back.fetch_sub(1, Ordering::SeqCst);
            }
            line.clear();
        }
        drop(open);
    });
}

/// Takes a place among the lines that wait to be shown, waiting for one when all are taken. Says whether a turn still
/// wants the line, and whether it had to wait: then `held_back` was raised and is still to be lowered by the caller.
fn wait_for_room(room: &SyncSender<()>, held_back: &AtomicUsize) -> (bool, bool) {
    match room.try_send(()) {
        Ok(()) => (true, false),
        Err(TrySendError::Disconnected(())) => (false, false),
        Err(TrySendError::Full(())) => {
            held_back.fetch_add(1, Ordering::SeqCst);
            (room.send(()).is_ok(), true)
        }
    }
}

fn exists(group: Pid) -> bool {
    test_kill_process_group(group).is_ok()
}

/// The sessions that processes of an ended child still live in.
#[derive(Default)]
pub struct Leftovers(Vec<i32>);

impl Leftovers {
    /// Remembers the session of a child that has been collected, if somebody is left in it.
    pub fn note(&mut self, group: &Group) {
        self.0.push(group.number());
        self.keep_ours(&processes());
    }

    /// Forgets the sessions nobody is left in. The number of such a session may be given to a stranger, who then is a
    /// process with that number; in ours that was the child, and it is gone. A stranger that got the number and has
    /// ended too, with others left in its session, cannot be told from ours.
    fn keep_ours(&mut self, all: &[Process]) {
        // Without a listing nothing is known. A real one is never empty.
        if all.is_empty() {
            return;
        }
        self.0.retain(|session| {
            all.iter().any(|process| process.session == Some(*session))
                && !all.iter().any(|process| process.pid == *session)
        });
    }
}

/// One process of the system.
struct Process {
    pid: i32,
    parent: i32,
    group: i32,
    session: Option<i32>,
}

impl Process {
    fn new([pid, parent, group]: [i32; 3]) -> Self {
        // Asked for by system call: what `ps` calls a session is not the same everywhere.
        let session = Pid::from_raw(pid).and_then(|pid| getsid(Some(pid)).ok());
        Process {
            pid,
            parent,
            group,
            session: session.map(|session| session.as_raw_nonzero().get()),
        }
    }
}

fn processes() -> Vec<Process> {
    let listing = Command::new("ps")
        .args(["-A", "-o", "pid=,ppid=,pgid="])
        .stdin(Stdio::null())
        .output();
    let listing = listing.map_or(Vec::new(), |output| output.stdout);
    let numbers = |line: &str| {
        line.split_whitespace()
            .map(|n| n.parse().ok())
            .collect::<Option<Vec<_>>>()
    };
    String::from_utf8_lossy(&listing)
        .lines()
        .filter_map(|line| numbers(line)?.try_into().ok().map(Process::new))
        .collect()
}

/// The groups besides `groups` that belong to what trellis has started: those of descendants, those in the sessions of
/// `groups`, and those in the sessions of ended children.
fn other_groups(groups: &[Group], left: &mut Leftovers) -> Vec<Pid> {
    let all = processes();
    left.keep_ours(&all);
    let own: Vec<i32> = groups.iter().map(Group::number).collect();
    let mut family = own.clone();
    let mut known = 0;
    while known < family.len() {
        let parent = family[known];
        family.extend(
            all.iter()
                .filter(|process| process.parent == parent)
                .map(|process| process.pid),
        );
        known += 1;
    }
    let is_ours = |process: &&Process| {
        family.contains(&process.pid)
            || process
                .session
                .is_some_and(|session| own.contains(&session) || left.0.contains(&session))
    };
    let mut others: Vec<i32> = all
        .iter()
        .filter(is_ours)
        .map(|process| process.group)
        .collect();
    others.sort_unstable();
    others.dedup();
    let trellis = getpgrp().as_raw_nonzero().get();
    others.retain(|group| *group > 1 && *group != trellis && !own.contains(group));
    others.into_iter().filter_map(Pid::from_raw).collect()
}

/// Ends everything that is still there: asked first, then forced after `patience`.
pub fn end(mut groups: Vec<Group>, left: &mut Leftovers, patience: Duration) {
    if groups.is_empty() && left.0.is_empty() {
        return;
    }
    let mut others = other_groups(&groups, left);
    for group in &groups {
        group.signal(Signal::TERM);
    }
    let start = Instant::now();
    let mut asked = false;
    loop {
        // A group is gone when its leader has been collected and nobody else is left in it.
        groups.retain_mut(|group| {
            group.ended();
            exists(group.pid())
        });
        others.retain(|group| exists(*group));
        if (groups.is_empty() && others.is_empty()) || start.elapsed() >= patience {
            break;
        }
        if !asked && (groups.is_empty() || start.elapsed() >= OWN_CLEANING) {
            asked = true;
            for group in &others {
                let _ = kill_process_group(*group, Signal::TERM);
            }
        }
        thread::sleep(Duration::from_millis(20));
    }
    for group in others {
        let _ = kill_process_group(group, Signal::KILL);
    }
    for mut group in groups {
        group.signal(Signal::KILL);
        let _ = group.child.wait();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[test]
    fn a_command_is_shown_as_it_could_be_typed() {
        let line =
            |words: &[&str]| command_line(&words.iter().map(OsString::from).collect::<Vec<_>>());
        assert_eq!(
            line(&["make", "test", "a b", "", "it's"]),
            r"make test 'a b' '' 'it'\''s'"
        );
        assert_eq!(line(&["make && make test"]), "make && make test");
    }

    /// Runs a shell line as trellis runs turns and jobs and gives the number it prints.
    fn shell(line: &str) -> (Group, i32) {
        let mut group = Group::spawn(
            Command::new("bash")
                .arg("-c")
                .arg(line)
                .stdout(Stdio::piped()),
            Stdio::null(),
        )
        .unwrap();
        let mut number = String::new();
        BufReader::new(group.child.stdout.take().unwrap())
            .read_line(&mut number)
            .unwrap();
        (group, number.trim().parse().unwrap())
    }

    fn is_alive(pid: i32) -> bool {
        processes().iter().any(|process| process.pid == pid)
    }

    #[test]
    fn a_group_made_by_a_child_ends_too() {
        let (group, inner) = shell("set -m; sleep 61 & echo $!; wait");
        assert!(is_alive(inner));
        end(
            vec![group],
            &mut Leftovers::default(),
            Duration::from_secs(2),
        );
        assert!(!is_alive(inner));
    }

    #[test]
    fn what_an_ended_child_left_behind_ends_too() {
        for line in ["sleep 62 & echo $!", "set -m; sleep 62 & echo $!"] {
            let (mut group, inner) = shell(line);
            group.collect();
            let mut left = Leftovers::default();
            left.note(&group);
            assert!(is_alive(inner), "{line}");
            end(Vec::new(), &mut left, Duration::from_secs(2));
            assert!(!is_alive(inner), "{line}");
        }
    }

    #[test]
    fn a_listing_that_failed_makes_nothing_forgotten() {
        let mut left = Leftovers(vec![1]);
        left.keep_ours(&[]);
        assert_eq!(left.0, [1]);
    }

    #[test]
    fn a_stranger_with_the_number_of_an_ended_child_is_left_alone() {
        let (mut stranger, _) = shell("echo $$; sleep 63");
        let mut left = Leftovers(vec![stranger.number()]);
        end(Vec::new(), &mut left, Duration::from_secs(2));
        assert_eq!(stranger.ended(), None);
        end(
            vec![stranger],
            &mut Leftovers::default(),
            Duration::from_secs(2),
        );
    }

    #[test]
    fn what_does_not_listen_is_forced_to_end() {
        let (group, inner) = shell("trap '' TERM; echo $$; while :; do sleep 0.1; done");
        end(
            vec![group],
            &mut Leftovers::default(),
            Duration::from_millis(300),
        );
        assert!(!is_alive(inner));
    }

    /// The search path that finds one of the `tellme` scripts of `tests/support/turns/`. They are files of the
    /// repository on purpose: a script written just before it is started can still be open in a process that another
    /// test has forked, and Linux then refuses to start it ("Text file busy").
    fn stand_in(kind: &str) -> (&'static str, OsString) {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/support/turns")
            .join(kind);
        ("PATH", folder.into())
    }

    #[test]
    fn a_turn_gets_its_prompt_on_standard_input_and_nothing_of_it_as_an_argument() {
        let folder = tempfile::tempdir().unwrap();
        let environment = [stand_in("records"), ("STAND_IN_OUT", folder.path().into())];
        let (sender, events) = channel();
        let prompt = "--new\nthe key is under the third stone";
        let (group, _shown) = start_turn(1, prompt, &environment, &sender).unwrap();
        let ended = |event| matches!(event, Event::TurnEnded { .. });
        assert!(events.iter().any(ended), "the turn did not end");
        let read = |name: &str| std::fs::read_to_string(folder.path().join(name)).unwrap();
        assert_eq!(read("arguments"), "1\n-r\n");
        assert_eq!(read("prompt"), prompt);
        end(
            vec![group],
            &mut Leftovers::default(),
            Duration::from_secs(2),
        );
    }

    #[test]
    fn a_long_prompt_does_not_hold_up_the_start_of_its_turn() {
        // Nobody reads. Were the prompt written by the caller, `start_turn` would not return before the end of the
        // stand-in; so it is called from a thread, and the test waits for it only so long.
        let path = [stand_in("sleeps")];
        let (sender, _events) = channel();
        let (done, started) = channel();
        thread::spawn(move || {
            let prompt = "x".repeat(PROMPT_LIMIT);
            let _ = done.send(start_turn(1, &prompt, &path, &sender));
        });
        let (group, _shown) = started
            .recv_timeout(Duration::from_secs(5))
            .expect("the start of the turn waited for its prompt to be read")
            .unwrap();
        end(
            vec![group],
            &mut Leftovers::default(),
            Duration::from_secs(2),
        );
    }

    #[test]
    fn a_turn_that_ends_without_reading_its_prompt_is_a_turn_that_ended() {
        let path = [stand_in("ends")];
        let (sender, events) = channel();
        let prompt = "x".repeat(PROMPT_LIMIT);
        let (mut group, _shown) = start_turn(1, &prompt, &path, &sender).unwrap();
        let ended = |event| matches!(event, Event::TurnEnded { .. });
        assert!(events.iter().any(ended), "the turn did not end");
        assert_eq!(group.collect().code(), Some(7));
    }

    #[test]
    fn what_a_turn_left_behind_cannot_keep_it_open_by_writing_on() {
        // The turn's own process ends at once; what it started writes without end, faster than its lines are taken
        // here. So a reader is held back nearly all the time - and still the lines move, and the turn has to end by
        // the limit: being held back keeps a turn open only while no line is taken at all.
        let (sender, events) = channel();
        let path = [stand_in("leaves-a-writer")];
        let began = Instant::now();
        let (group, shown) = start_turn(1, "x", &path, &sender).unwrap();
        let mut ended = false;
        while began.elapsed() < LAST_OUTPUT_LIMIT + Duration::from_secs(5) {
            match events.recv_timeout(Duration::from_secs(1)) {
                Ok(Event::TurnEnded { .. }) => {
                    ended = true;
                    break;
                }
                Ok(_) => {
                    thread::sleep(Duration::from_millis(2));
                    let _ = shown.try_recv();
                }
                Err(_) => {}
            }
        }
        assert!(ended, "the turn was kept open by what it left behind");
        assert!(began.elapsed() >= LAST_OUTPUT_LIMIT);
        let mut left = Leftovers::default();
        let mut group = group;
        group.collect();
        left.note(&group);
        end(Vec::new(), &mut left, Duration::from_secs(2));
    }

    #[test]
    fn a_turn_whose_lines_nobody_takes_is_not_ended_with_lines_unread() {
        // 600 short lines and the end of the process: more than may wait, and nobody takes one for two seconds - four
        // times the silence that ends a turn. Then they are taken, and every one has to come before the end.
        let (sender, events) = channel();
        let path = [stand_in("writes-600-lines")];
        let (group, shown) = start_turn(1, "x", &path, &sender).unwrap();
        thread::sleep(Duration::from_secs(2));
        let mut lines = 0;
        loop {
            match events.recv_timeout(Duration::from_secs(10)) {
                Ok(Event::TurnEnded { .. }) => break,
                Ok(_) => {
                    lines += 1;
                    let _ = shown.try_recv();
                }
                Err(_) => panic!("the turn did not end"),
            }
        }
        assert_eq!(lines, 600);
        end(
            vec![group],
            &mut Leftovers::default(),
            Duration::from_secs(2),
        );
    }

    #[test]
    fn a_turn_whose_lines_are_taken_slowly_is_not_ended_before_its_last_line() {
        // 600 lines and the end of the process at once; then a line is taken every 5 ms. When the limit for what a
        // turn left behind has passed, fewer than 500 of them have been taken or wait - but these lines are the turn's
        // own, and every one has to come.
        let (sender, events) = channel();
        let path = [stand_in("writes-600-lines")];
        let began = Instant::now();
        let (group, shown) = start_turn(1, "x", &path, &sender).unwrap();
        let mut lines = 0;
        loop {
            match events.recv_timeout(Duration::from_secs(10)) {
                Ok(Event::TurnEnded { .. }) => break,
                Ok(_) => {
                    lines += 1;
                    thread::sleep(Duration::from_millis(5));
                    let _ = shown.try_recv();
                }
                Err(_) => panic!("the turn did not end"),
            }
        }
        assert_eq!(lines, 600);
        assert!(
            began.elapsed() > LAST_OUTPUT_LIMIT,
            "taken too fast to say anything"
        );
        end(
            vec![group],
            &mut Leftovers::default(),
            Duration::from_secs(2),
        );
    }

    /// Says how much was read of it.
    struct Read12k(usize);

    impl Read for Read12k {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let read = buffer.len().min(12_000 - self.0);
            buffer[..read].fill(b'x');
            self.0 += read;
            Ok(read)
        }
    }

    #[test]
    fn output_is_copied_to_the_end_of_the_file() {
        let folder = tempfile::tempdir().unwrap();
        let log = folder.path().join("1.log");
        std::fs::write(&log, "before\n").unwrap();
        let mut from = Read12k(0);
        let nothing = |reason: &str| panic!("nothing is missing, and yet: {reason}");
        assert_eq!(copy_into(&mut from, &log, nothing), Ok(()));
        assert_eq!(std::fs::read(&log).unwrap().len(), 7 + 12_000);
        assert!(!incomplete_mark(&log).exists());
    }

    #[test]
    fn a_file_that_cannot_be_written_does_not_stop_the_reading_and_is_marked() {
        // The output file is a folder: it cannot be opened for writing. Everything is still read, so that the job is
        // not held up. Trellis is told why the output is not there, and the file beside it says so too.
        let folder = tempfile::tempdir().unwrap();
        let log = folder.path().join("1.log");
        std::fs::create_dir(&log).unwrap();
        let mut from = Read12k(0);
        let told = RefCell::new(Vec::new());
        let tell = |reason: &str| told.borrow_mut().push(reason.to_string());
        assert!(copy_into(&mut from, &log, tell).is_err());
        assert_eq!(from.0, 12_000, "the reading stopped");
        let reason = std::fs::read_to_string(incomplete_mark(&log)).unwrap();
        assert!(!reason.trim().is_empty());
        assert_eq!(*told.borrow(), [reason.trim()]);
    }

    #[test]
    fn copying_that_finds_its_log_gone_says_so_and_leaves_no_mark() {
        // Trellis has taken the log away again, because the job could not be started, before the copying came to open
        // it. The next job gets the number, and would be given the mark too.
        let folder = tempfile::tempdir().unwrap();
        let log = folder.path().join("1.log");
        let told = RefCell::new(0);
        assert!(copy_into(std::io::empty(), &log, |_| *told.borrow_mut() += 1).is_err());
        assert_eq!(*told.borrow(), 1);
        assert_eq!(std::fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    /// Waits as at the end of a job, and gives what is told and the time it took. Not on this thread: a waiting without
    /// end is to be a test that fails, not one that never ends.
    fn waited(
        settled: Receiver<()>,
        all_there: impl Fn() -> bool + Send + 'static,
    ) -> (Vec<Option<String>>, Duration) {
        let (tell, told) = channel();
        let (done, end) = channel();
        let began = Instant::now();
        thread::spawn(move || {
            await_output(&settled, all_there, |missing| tell.send(missing).unwrap());
            let _ = done.send(());
        });
        let end = end.recv_timeout(LAST_COPY_LIMIT + Duration::from_secs(10));
        end.expect("it waits without end");
        (told.try_iter().collect(), began.elapsed())
    }

    #[test]
    fn lost_output_ends_the_waiting_while_the_copying_goes_on() {
        let (sign, settled) = channel();
        sign.send(()).unwrap();
        // The log will never have its size.
        let (told, took) = waited(settled, || false);
        assert_eq!(told, []);
        assert!(took < LAST_COPY_LIMIT, "it took {took:?}");
        drop(sign);
    }

    #[test]
    fn output_nothing_is_known_about_counts_as_missing_after_the_limit() {
        let (sign, settled) = channel();
        let (told, took) = waited(settled, || false);
        let [Some(reason)] = &told[..] else {
            panic!("it is not said that output is missing: {told:?}");
        };
        assert!(
            reason.contains("seconds after the job had ended"),
            "{reason}"
        );
        assert!(took >= LAST_COPY_LIMIT, "it took only {took:?}");
        drop(sign);
    }

    #[test]
    fn output_that_is_all_there_ends_the_waiting() {
        // The copying has ended. Whatever the size of the log, nothing more will come.
        let (sign, settled) = channel();
        drop(sign);
        assert_eq!(waited(settled, || false).0, []);
        // It goes on, for something the job left behind, and the log has its size. The copying had its time to end.
        let (sign, settled) = channel();
        let (told, took) = waited(settled, || true);
        assert_eq!(told, []);
        assert!(
            took >= COPYING_ENDS && took < LAST_COPY_LIMIT,
            "it took {took:?}"
        );
        drop(sign);
    }

    #[test]
    fn a_pipe_knows_whether_anybody_can_still_write() {
        let (output, mut input) = std::io::pipe().unwrap();
        let pipe = Pipe::of(&output);
        assert!(pipe.has_writers());
        input.write_all(b"not read yet").unwrap();
        assert!(pipe.has_writers());
        drop(input);
        assert!(!pipe.has_writers(), "with something still in it");
        pipe.drain();
        assert!(!pipe.has_writers(), "and when it is empty");
    }

    /// What is heard of a shell line in the place of the process that copies a job's output: every word that is told,
    /// and the signs for the waiting. The line runs on until its input is closed.
    fn heard(
        line: &str,
    ) -> (
        std::process::ChildStdin,
        Receiver<Option<String>>,
        Receiver<()>,
    ) {
        let mut child = Command::new("sh")
            .args(["-c", line])
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let input = child.stdin.take().unwrap();
        let (sender, told) = channel();
        let tell = move |missing| {
            let _ = sender.send(missing);
        };
        let pipe = Pipe::of(&std::io::pipe().unwrap().0);
        (input, told, listen(child, pipe, tell))
    }

    const PATIENCE: Duration = Duration::from_secs(10);

    #[test]
    fn lost_output_is_told_while_the_copying_goes_on() {
        let (input, told, settled) =
            heard("echo 'lost: no room' >&2; read -r x; echo 'lost: more' >&2; exit 1");
        assert_eq!(told.recv_timeout(PATIENCE), Ok(Some("no room".to_string())));
        assert_eq!(settled.recv_timeout(PATIENCE), Ok(()));
        // It has said what it has to say. That it ends badly is no news.
        drop(input);
        assert_eq!(
            told.recv_timeout(PATIENCE),
            Err(RecvTimeoutError::Disconnected)
        );
        assert_eq!(
            settled.recv_timeout(PATIENCE),
            Err(RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    fn copying_that_ends_badly_is_told_with_its_words_or_without() {
        for (line, how) in [
            ("kill -9 $$", "signal: 9"),
            ("exit 3", "exit status: 3"),
            (
                "printf '\\n\\nit panicked\\nand more\\n' >&2; exit 101",
                "exit status: 101, saying: it panicked",
            ),
        ] {
            let (_input, told, settled) = heard(line);
            let reason = told.recv_timeout(PATIENCE).expect("nobody has noticed");
            let reason = reason.expect("a reason");
            assert!(reason.contains(how), "{reason}");
            assert_eq!(settled.recv_timeout(PATIENCE), Ok(()));
        }
    }

    #[test]
    fn copying_that_ends_well_has_lost_nothing() {
        // Told also when nobody has doubted it: a job can have been reported before, because its last output took too
        // long.
        // The system can write a warning at the start of every program. It is not about the output.
        for line in ["exit 0", "echo 'a library was not found' >&2"] {
            let (_input, told, settled) = heard(line);
            assert_eq!(told.recv_timeout(PATIENCE), Ok(None), "{line}");
            assert_eq!(
                settled.recv_timeout(PATIENCE),
                Err(RecvTimeoutError::Disconnected)
            );
        }
    }

    #[test]
    fn a_turn_that_writes_without_end_waits_for_the_screen() {
        let (sender, events) = channel();
        let path = [stand_in("writes-without-end")];
        let (group, shown) = start_turn(1, "x", &path, &sender).unwrap();
        // Two waits, not one. That the turn has begun to write may take as long as a process takes to start on a busy
        // machine; that no more lines are coming shows in a short silence.
        let first = events.recv_timeout(Duration::from_secs(10));
        assert!(first.is_ok(), "no line came from the turn");
        let next = || events.recv_timeout(Duration::from_millis(300)).ok();
        let arrived = || std::iter::from_fn(next).take(1000).count();
        assert_eq!(1 + arrived(), WAITING_LINES);
        // One line was shown, so one more may come: an arrival again, with the long wait, and then silence.
        shown.recv().unwrap();
        let more = events.recv_timeout(Duration::from_secs(10));
        assert!(more.is_ok(), "no further line came after one was shown");
        assert_eq!(arrived(), 0);
        end(
            vec![group],
            &mut Leftovers::default(),
            Duration::from_secs(2),
        );
    }
}
