//! The loop: events in; turns, jobs, state and screen out.

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::io::{IsTerminal, stdin, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use crossterm::event::{Event as Terminal, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::Refusal;
use crate::bg::{self, Answer, Caller, Listener, Request};
use crate::input::Input;
use crate::process::{self, Group, Leftovers};
use crate::queue::{Prompt, Queue};
use crate::screen::{Entry, Screen};
use crate::state::{Folder, Job, JobState, Pending, Place, State};
use crate::text::{count, grouped, shorten};
use crate::wake;

/// How long what is running may take to end when it is asked to.
const PATIENCE: Duration = Duration::from_secs(2);

/// How long an ending trellis waits to be told what has become of the last output of its jobs. As a rule that takes
/// milliseconds; it is long only when a job has left something behind that trellis cannot end.
const LAST_WORDS: Duration = Duration::from_millis(500);

/// As much of a command as a notice shows.
const COMMAND: usize = 200;

/// What the threads tell the loop. Every change begins with one of these.
pub enum Event {
    Terminal(Terminal),
    /// The terminal is gone, or the system wants trellis to end.
    Close,
    Progress {
        turn: u64,
        line: String,
    },
    Reply {
        turn: u64,
        line: String,
    },
    /// The terminal has taken a line of a turn.
    Shown {
        turn: u64,
    },
    TurnEnded {
        turn: u64,
    },
    JobRequested {
        request: Request,
        caller: Caller,
    },
    /// What has become of a job's output: why not all of it is in its file, or nothing when all of it is.
    JobOutput {
        number: u32,
        missing: Option<String>,
    },
    JobEnded {
        number: u32,
    },
}

struct Turn {
    id: u64,
    prompt: Prompt,
    /// Missing only while the turn is being started.
    running: Option<(Group, Receiver<()>)>,
}

struct App {
    events: Sender<Event>,
    folder: Folder,
    listener: Listener,
    screen: Screen,
    input: Input,
    queue: Queue,
    turn: Option<Turn>,
    turns: u64,
    /// Every job of the workspace, and the prompts as they were last kept.
    state: State,
    running: BTreeMap<u32, Group>,
    left: Leftovers,
    /// The operator has asked to leave while something was running.
    leaving: bool,
}

pub fn run() -> Result<(), Refusal> {
    let workspace = workspace()?;
    if !stdin().is_terminal() || !stdout().is_terminal() {
        return Err("the conversation needs a terminal".to_string().into());
    }
    let (folder, kept) = Folder::open(&workspace)?;
    let (sender, events) = channel();
    watch_signals(sender.clone())?;
    let listener =
        Listener::open(sender.clone()).map_err(|error| format!("no socket for jobs: {error}"))?;
    let screen = Screen::open().map_err(|error| format!("the terminal cannot be used: {error}"))?;
    watch_terminal(sender.clone());
    let mut app = App {
        events: sender,
        folder,
        listener,
        screen,
        input: Input::default(),
        queue: Queue::default(),
        turn: None,
        turns: 0,
        state: State::default(),
        running: BTreeMap::new(),
        left: Leftovers::default(),
        leaving: false,
    };
    let name = workspace
        .file_name()
        .unwrap_or(workspace.as_os_str())
        .to_string_lossy()
        .into_owned();
    app.write(&[
        Entry::Title(&format!("trellis · {name}")),
        Entry::Hint("Type a prompt and press Enter. Ctrl+D leaves."),
        Entry::Gap,
    ]);
    app.take_up(kept);
    while let Ok(event) = events.recv() {
        if !app.handle(event) {
            break;
        }
    }
    app.close(&events);
    Ok(())
}

/// The workspace the operator has chosen in the shell.
fn workspace() -> Result<PathBuf, String> {
    let chosen = env::var_os("TELL_ME_HOME").filter(|value| !value.is_empty());
    let chosen = chosen.ok_or("no workspace: TELL_ME_HOME is not set")?;
    let path = Path::new(&chosen);
    match path.canonicalize() {
        Ok(path) if path.is_dir() => Ok(path),
        _ => Err(format!("the workspace is not a folder: {}", path.display())),
    }
}

fn watch_signals(events: Sender<Event>) -> Result<(), String> {
    use signal_hook::consts::{SIGCHLD, SIGHUP, SIGINT, SIGTERM};
    // A parent that ignores the ends of its children hands that on, and the system would then not tell how they ended.
    signal_hook::flag::register(SIGCHLD, Arc::new(AtomicBool::new(false)))
        .map_err(|error| format!("signals cannot be watched: {error}"))?;
    let mut signals = signal_hook::iterator::Signals::new([SIGHUP, SIGINT, SIGTERM])
        .map_err(|error| format!("signals cannot be watched: {error}"))?;
    thread::spawn(move || {
        for _ in signals.forever() {
            let _ = events.send(Event::Close);
        }
    });
    Ok(())
}

fn watch_terminal(events: Sender<Event>) {
    thread::spawn(move || {
        while let Ok(event) = crossterm::event::read() {
            if events.send(Event::Terminal(event)).is_err() {
                return;
            }
        }
        let _ = events.send(Event::Close);
    });
}

fn failure(status: ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("the turn failed (exit code {code})"),
        None => format!("the turn failed ({status})"),
    }
}

impl App {
    /// Takes up what an earlier trellis left: it is shown, and nothing of it runs by itself.
    fn take_up(&mut self, mut kept: State) {
        let mut reports = Vec::new();
        let mut lost = Vec::new();
        // What still counts as running belongs to a trellis that was killed and could end nothing.
        let mut turn_left_running = false;
        for Pending { place, prompt, .. } in std::mem::take(&mut kept.prompts) {
            match (prompt, place) {
                (Prompt::Report { job_number }, Place::Waiting) => reports.push(job_number),
                (Prompt::Report { job_number }, _) => {
                    lost.push(format!(
                        "cut off: the turn for the report of job {job_number}"
                    ));
                }
                (Prompt::Operator { text }, Place::Waiting) => {
                    lost.push(format!("not run: {text}"))
                }
                (Prompt::Operator { text }, _) => lost.push(format!("cut off: {text}")),
            }
            turn_left_running |= place == Place::Running;
        }
        for job in kept
            .jobs
            .iter_mut()
            .filter(|job| job.state == JobState::Running)
        {
            job.state = JobState::CutOff;
            job.trellis_killed = true;
            reports.push(job.number);
        }
        self.state = kept;
        reports.retain(|number| self.state.jobs.iter().any(|job| job.number == *number));
        for number in &reports {
            let job = self.state.job(*number);
            let notice = match job.state {
                JobState::CutOff if job.trellis_killed => format!(
                    "job {number} was cut off when trellis was killed, and may still be running: {}",
                    shorten(&job.command, COMMAND)
                ),
                JobState::CutOff => format!(
                    "job {number} was cut off when trellis ended: {}",
                    shorten(&job.command, COMMAND)
                ),
                _ => format!(
                    "job {number} had ended ({}): {}",
                    job.result(),
                    shorten(&job.command, COMMAND)
                ),
            };
            self.write(&[Entry::Notice(&notice)]);
        }
        for line in &lost {
            self.write(&[Entry::Failure(line)]);
        }
        if turn_left_running {
            self.write(&[Entry::Notice(
                "trellis was killed: the cut-off turn may still be running",
            )]);
        }
        if !reports.is_empty() || !lost.is_empty() {
            self.write(&[Entry::Gap]);
        }
        self.queue = Queue::holding(reports);
        self.save();
        self.write(&[]);
    }

    /// Handles one event; `false` ends trellis.
    fn handle(&mut self, event: Event) -> bool {
        match event {
            Event::Close => return false,
            Event::Terminal(Terminal::Key(key)) if key.kind != KeyEventKind::Release => {
                return self.key(key);
            }
            Event::Terminal(Terminal::Paste(text)) => {
                self.leaving = false;
                self.input.insert(&text);
                self.write(&[]);
            }
            Event::Terminal(Terminal::Resize(..)) => self.write(&[]),
            Event::Terminal(_) => {}
            Event::Progress { turn, line } => self.output(turn, &Entry::Progress(&line)),
            Event::Reply { turn, line } => self.output(turn, &Entry::Reply(&line)),
            Event::Shown { turn } => self.shown(turn),
            Event::TurnEnded { turn } => {
                if self.is_running(turn) {
                    self.turn_ended();
                }
            }
            Event::JobRequested { request, caller } => caller.answer(&self.start_job(&request)),
            Event::JobOutput { number, missing } => {
                // Kept as soon as it is known, and not at the end of the job: trellis may end before that.
                if self.state.job(number).output_became(missing) {
                    self.save();
                }
            }
            Event::JobEnded { number } => {
                if let Some(mut group) = self.running.remove(&number) {
                    let status = group.collect();
                    self.left.note(&group);
                    self.job_ended(number, status);
                    self.next_turn();
                }
            }
        }
        true
    }

    /// Shows a line of the running turn and lets its reader go on. A process that an ended turn left behind is not shown.
    fn output(&mut self, turn: u64, entry: &Entry) {
        if self.is_running(turn) {
            let status = self.status();
            let events = self.events.clone();
            // Room for the next line is made when the terminal has taken this one, not when it is handed over: a
            // terminal that does not read would otherwise let a turn fill trellis with what it writes.
            self.screen.write_then(
                std::slice::from_ref(entry),
                &status,
                &self.input,
                move || {
                    let _ = events.send(Event::Shown { turn });
                },
            );
        }
    }

    /// Lets the reader of the running turn go on by one line.
    fn shown(&mut self, turn: u64) {
        if !self.is_running(turn) {
            return;
        }
        if let Some((_, shown)) = self.turn.as_ref().and_then(|turn| turn.running.as_ref()) {
            let _ = shown.try_recv();
        }
    }

    fn is_running(&self, id: u64) -> bool {
        self.turn.as_ref().is_some_and(|turn| turn.id == id)
    }

    fn key(&mut self, key: KeyEvent) -> bool {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        if key.code == KeyCode::Char('d') && control && self.input.is_empty() {
            return !self.leave();
        }
        self.leaving = false;
        match (key.code, control) {
            (KeyCode::Char('c'), true) => self.input.clear(),
            (KeyCode::Char('a'), true) | (KeyCode::Home, _) => self.input.home(),
            (KeyCode::Char('e'), true) | (KeyCode::End, _) => self.input.end(),
            (KeyCode::Char('u'), true) => self.input.delete_to_start(),
            (KeyCode::Char('k'), true) => self.input.delete_to_end(),
            (KeyCode::Char('w'), true) => self.input.delete_word(),
            (KeyCode::Char('d'), true) | (KeyCode::Delete, _) => self.input.delete(),
            (KeyCode::Backspace, _) => self.input.backspace(),
            (KeyCode::Left, _) => self.input.left(),
            (KeyCode::Right, _) => self.input.right(),
            (KeyCode::Char(c), false) => self.input.insert(c.encode_utf8(&mut [0; 4])),
            (KeyCode::Enter, _) => self.enter(),
            _ => {}
        }
        self.write(&[]);
        true
    }

    /// Sends what is on the input line. A prompt longer than `tellme` reads stays there, and the operator is told: sent,
    /// its end would be dropped without anybody knowing.
    fn enter(&mut self) {
        let size = self.input.bytes();
        if size > process::PROMPT_LIMIT {
            self.write(&[Entry::Notice(&format!(
                "the prompt is too long: {} bytes, at most {}. It was not sent and is still on the input line.",
                grouped(size),
                grouped(process::PROMPT_LIMIT)
            ))]);
            return;
        }
        if let Some(text) = self.input.take() {
            self.send(text);
        }
    }

    /// Whether trellis may end now. What is running is named first, and ended only when asked again.
    fn leave(&mut self) -> bool {
        let (turns, jobs) = (usize::from(self.turn.is_some()), self.running.len());
        if self.leaving || turns + jobs == 0 {
            return true;
        }
        self.leaving = true;
        let parts = [(turns, "turn"), (jobs, "job")]
            .into_iter()
            .filter(|(n, _)| *n > 0);
        let running = parts
            .map(|(n, name)| count(n, name))
            .collect::<Vec<_>>()
            .join(" and ");
        let them = if turns + jobs == 1 { "it" } else { "them" };
        self.write(&[Entry::Notice(&format!(
            "still running: {running}. Press Ctrl+D again to end {them} and leave."
        ))]);
        false
    }

    fn send(&mut self, text: String) {
        if self.turn.is_some() {
            self.write(&[Entry::Waiting(&text)]);
        }
        self.queue.push(Prompt::Operator { text });
        self.save();
        self.next_turn();
    }

    /// Starts the next turn, unless one is running.
    fn next_turn(&mut self) {
        while self.turn.is_none() {
            let Some(prompt) = self.queue.next() else {
                break;
            };
            let text = match &prompt {
                Prompt::Operator { text } => {
                    self.write(&[Entry::Prompt(text)]);
                    text.clone()
                }
                Prompt::Report { job_number } => {
                    self.write(&[Entry::Notice(&format!(
                        "handling the report of job {job_number}"
                    ))]);
                    wake::prompt(
                        self.state.job(*job_number),
                        &self.folder.log_path(*job_number),
                    )
                }
            };
            self.turns += 1;
            self.leaving = false;
            // Kept as running before it runs: a prompt that has reached the agent is never run again.
            self.turn = Some(Turn {
                id: self.turns,
                prompt,
                running: None,
            });
            self.save();
            match process::start_turn(self.turns, &text, &self.turn_environment(), &self.events) {
                Ok(running) => self.turn.as_mut().expect("the new turn").running = Some(running),
                Err(error) => self.turn_not_started(&error),
            }
        }
        self.write(&[]);
    }

    /// Nobody has got the prompt. The operator sees that and can send theirs again; a report waits for a better moment.
    fn turn_not_started(&mut self, error: &str) {
        let turn = self.turn.take().expect("the new turn");
        if let Prompt::Report { job_number } = turn.prompt {
            self.queue.hold(job_number);
        }
        self.write(&[Entry::Failure(error), Entry::Gap]);
        self.save();
    }

    /// What a turn gets besides the operator's environment: the way to this trellis.
    fn turn_environment(&self) -> Vec<(&'static str, OsString)> {
        let mut environment = vec![(bg::SOCKET, self.listener.socket().into())];
        let own = env::current_exe()
            .ok()
            .and_then(|program| Some(program.parent()?.to_path_buf()));
        let path = env::var_os("PATH").unwrap_or_default();
        if let Ok(path) = env::join_paths(env::split_paths(&path).chain(own)) {
            environment.push(("PATH", path));
        }
        environment
    }

    fn turn_ended(&mut self) {
        let turn = self.turn.take().expect("a turn is running");
        let (mut group, _) = turn.running.expect("a running turn has a process");
        let status = group.collect();
        self.left.note(&group);
        match turn.prompt {
            Prompt::Operator { .. } if status.success() => self.queue.release_held(),
            // Nobody may have read the report. The operator can send their own prompt again.
            Prompt::Report { job_number } if !status.success() => self.queue.hold(job_number),
            _ => {}
        }
        // Kept before it is shown: what the operator sees has happened, also after a kill.
        self.save();
        if !status.success() {
            self.write(&[Entry::Failure(&failure(status))]);
        }
        self.write(&[Entry::Gap]);
        self.next_turn();
    }

    fn start_job(&mut self, request: &Request) -> Answer {
        let number = self.state.next_job();
        self.folder
            .create_log(number)
            .map_err(|error| format!("no output file for the job: {error}"))?;
        let log = self.folder.log_path(number);
        let command = process::command_line(&request.command);
        // Kept before it runs: whatever happens to trellis, a job that has run is known.
        self.state.jobs.push(Job {
            number,
            command: command.clone(),
            state: JobState::Running,
            exit_code: None,
            signal: None,
            trellis_killed: false,
            incomplete: None,
        });
        self.save();
        match process::start_job(number, request, &log, &self.events) {
            Ok(group) => self.running.insert(number, group),
            Err(error) => {
                self.state.jobs.pop();
                self.save();
                self.folder.remove_log(number);
                return Err(error);
            }
        };
        self.leaving = false;
        self.write(&[Entry::Notice(&format!(
            "job {number} started: {}",
            shorten(&command, COMMAND)
        ))]);
        Ok(number)
    }

    /// Notes how a job ended, and lets its report wait.
    fn job_ended(&mut self, number: u32, status: ExitStatus) {
        let job = self.state.job(number);
        job.end(status);
        let notice = format!(
            "job {number} ended ({}): {}",
            job.result(),
            shorten(&job.command, COMMAND)
        );
        self.queue.push(Prompt::Report { job_number: number });
        self.save();
        self.write(&[Entry::Notice(&notice)]);
    }

    fn status(&self) -> String {
        let mut parts = vec![
            if self.turn.is_some() {
                "turn running"
            } else {
                "ready"
            }
            .to_string(),
        ];
        let (prompts, reports) = self.queue.counts();
        let waiting: Vec<String> = [(prompts, "prompt"), (reports, "report")]
            .into_iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, name)| count(n, name))
            .collect();
        if !waiting.is_empty() {
            parts.push(format!("{} waiting", waiting.join(" and ")));
        }
        if self.queue.held() > 0 {
            parts.push(format!(
                "{} waiting for your next prompt",
                count(self.queue.held(), "report")
            ));
        }
        if !self.running.is_empty() {
            parts.push(format!("{} running", count(self.running.len(), "job")));
        }
        parts.join(" · ")
    }

    fn write(&mut self, entries: &[Entry]) {
        let status = self.status();
        self.screen.write(entries, &status, &self.input);
    }

    /// Keeps the state as it is now.
    fn save(&mut self) {
        self.keep(Place::Running);
    }

    /// Keeps the state, with this place for the prompt whose turn has begun.
    fn keep(&mut self, begun: Place) {
        let running = self.turn.iter().map(|turn| (begun, turn.prompt.clone()));
        let waiting = self
            .queue
            .all()
            .into_iter()
            .map(|prompt| (Place::Waiting, prompt));
        self.state.prompts = running
            .chain(waiting)
            .zip(1..)
            .map(|((place, prompt), position)| Pending {
                position,
                place,
                prompt,
            })
            .collect();
        if let Err(error) = self.folder.save(&self.state) {
            self.write(&[Entry::Failure(&format!(
                "the state could not be kept: {error}"
            ))]);
        }
    }

    /// Ends what is running. The state is kept first, so that a harder end from outside loses nothing.
    fn close(&mut self, events: &Receiver<Event>) {
        let mut groups = Vec::new();
        let jobs: Vec<u32> = self.running.keys().copied().collect();
        for (number, mut group) in std::mem::take(&mut self.running) {
            if let Some(status) = group.ended() {
                self.left.note(&group);
                self.job_ended(number, status);
                continue;
            }
            self.state.job(number).state = JobState::CutOff;
            self.queue.push(Prompt::Report { job_number: number });
            groups.push(group);
        }
        self.keep(Place::CutOff);
        groups.extend(
            self.turn
                .take()
                .and_then(|turn| turn.running)
                .map(|(group, _)| group),
        );
        process::end(groups, &mut self.left, PATIENCE);
        self.last_words(jobs, events);
    }

    /// Hears what has become of the output of the jobs that were running: what they wrote last may not have found room.
    fn last_words(&mut self, mut jobs: Vec<u32>, events: &Receiver<Event>) {
        // Of a job that has lost output already nothing more is told.
        jobs.retain(|number| self.state.job(*number).incomplete.is_none());
        let end = Instant::now() + LAST_WORDS;
        let mut changed = false;
        while !jobs.is_empty()
            && let Ok(event) = events.recv_timeout(end.saturating_duration_since(Instant::now()))
        {
            if let Event::JobOutput { number, missing } = event {
                jobs.retain(|job| *job != number);
                changed |= self.state.job(number).output_became(missing);
            }
        }
        if changed {
            // Nobody reads the screen any more, so nobody can be told when this fails.
            let _ = self.folder.save(&self.state);
        }
    }
}
