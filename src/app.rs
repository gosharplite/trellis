//! The loop: events in; turns, jobs, state and screen out.

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::io::{IsTerminal, stdin, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

use crossterm::event::{Event as Terminal, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::Refusal;
use crate::bg::{self, Answer, Caller, Listener, Request};
use crate::input::Input;
use crate::process::{self, Group};
use crate::queue::{Prompt, Queue};
use crate::screen::{Entry, Screen};
use crate::state::{Folder, Job, JobState, Pending, Place, State};
use crate::text::count;
use crate::wake;

/// How long what is running may take to end when it is asked to.
const PATIENCE: Duration = Duration::from_secs(2);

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
    TurnEnded {
        turn: u64,
    },
    JobRequested {
        request: Request,
        caller: Caller,
    },
    JobEnded {
        number: u32,
    },
}

struct Turn {
    id: u64,
    prompt: Prompt,
    group: Group,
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
    for event in events {
        if !app.handle(event) {
            break;
        }
    }
    app.close();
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
    use signal_hook::consts::{SIGHUP, SIGINT, SIGTERM};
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
        for Pending { place, prompt, .. } in std::mem::take(&mut kept.prompts) {
            match (prompt, place) {
                (Prompt::Report { job_number }, Place::Waiting) => reports.push(job_number),
                (Prompt::Report { job_number }, Place::Running) => {
                    lost.push(format!(
                        "cut off: the turn for the report of job {job_number}"
                    ));
                }
                (Prompt::Operator { text }, Place::Waiting) => {
                    lost.push(format!("not run: {text}"))
                }
                (Prompt::Operator { text }, Place::Running) => {
                    lost.push(format!("cut off: {text}"))
                }
            }
        }
        // A job that still counts as running belongs to a trellis that was killed.
        for job in kept
            .jobs
            .iter_mut()
            .filter(|job| job.state == JobState::Running)
        {
            job.state = JobState::CutOff;
            reports.push(job.number);
        }
        self.state = kept;
        reports.retain(|number| self.state.jobs.iter().any(|job| job.number == *number));
        for number in &reports {
            let job = self.state.job(*number);
            let notice = match job.state {
                JobState::CutOff => format!(
                    "job {number} was cut off when trellis ended: {}",
                    job.command
                ),
                _ => format!("job {number} had ended ({}): {}", job.result(), job.command),
            };
            self.write(&[Entry::Notice(&notice)]);
        }
        for line in &lost {
            self.write(&[Entry::Failure(line)]);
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
            Event::Progress { turn, line } if self.is_running(turn) => {
                self.write(&[Entry::Progress(&line)])
            }
            Event::Reply { turn, line } if self.is_running(turn) => {
                self.write(&[Entry::Reply(&line)])
            }
            // A process the turn left behind still writes.
            Event::Progress { .. } | Event::Reply { .. } => {}
            Event::TurnEnded { turn } => {
                if self.is_running(turn) {
                    self.turn_ended();
                }
            }
            Event::JobRequested { request, caller } => caller.answer(&self.start_job(&request)),
            Event::JobEnded { number } => {
                if let Some(mut group) = self.running.remove(&number) {
                    self.job_ended(number, group.collect());
                    self.next_turn();
                }
            }
        }
        true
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
            (KeyCode::Enter, _) => {
                if let Some(text) = self.input.take() {
                    self.send(text);
                }
            }
            _ => {}
        }
        self.write(&[]);
        true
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
            match process::start_turn(self.turns, &text, &self.turn_environment(), &self.events) {
                Ok(group) => {
                    self.turn = Some(Turn {
                        id: self.turns,
                        prompt,
                        group,
                    })
                }
                Err(error) => self.write(&[Entry::Failure(&error), Entry::Gap]),
            }
            self.save();
        }
        self.write(&[]);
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
        let mut turn = self.turn.take().expect("a turn is running");
        let status = turn.group.collect();
        if status.success() {
            if matches!(turn.prompt, Prompt::Operator { .. }) {
                self.queue.release_held();
            }
            self.write(&[Entry::Gap]);
        } else {
            self.write(&[Entry::Failure(&failure(status)), Entry::Gap]);
        }
        self.save();
        self.next_turn();
    }

    fn start_job(&mut self, request: &Request) -> Answer {
        let number = self.state.next_job();
        let log = self
            .folder
            .create_log(number)
            .map_err(|error| format!("no output file for the job: {error}"))?;
        let started = process::start_job(number, request, log, &self.events);
        let group = started.inspect_err(|_| self.folder.remove_log(number))?;
        self.running.insert(number, group);
        let command = process::command_line(&request.command);
        self.write(&[Entry::Notice(&format!("job {number} started: {command}"))]);
        self.state.jobs.push(Job {
            number,
            command,
            state: JobState::Running,
            exit_code: None,
            signal: None,
        });
        self.save();
        Ok(number)
    }

    /// Notes how a job ended, and lets its report wait.
    fn job_ended(&mut self, number: u32, status: ExitStatus) {
        let job = self.state.job(number);
        job.end(status);
        let notice = format!("job {number} ended ({}): {}", job.result(), job.command);
        self.queue.push(Prompt::Report { job_number: number });
        self.write(&[Entry::Notice(&notice)]);
        self.save();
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
                "{} waiting for your first prompt",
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
        let running = self
            .turn
            .iter()
            .map(|turn| (Place::Running, turn.prompt.clone()));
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
    fn close(&mut self) {
        let mut groups = Vec::new();
        for (number, mut group) in std::mem::take(&mut self.running) {
            if let Some(status) = group.ended() {
                self.job_ended(number, status);
                continue;
            }
            self.state.job(number).state = JobState::CutOff;
            self.queue.push(Prompt::Report { job_number: number });
            groups.push(group);
        }
        self.save();
        groups.extend(self.turn.take().map(|turn| turn.group));
        process::end(groups, PATIENCE);
    }
}
