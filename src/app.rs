//! The loop: events in; turns, jobs, state and screen out.

use std::env;
use std::io::{IsTerminal, stdin, stdout};
use std::path::{Path, PathBuf};
use std::process::ExitStatus;
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::Duration;

use crossterm::event::{Event as Terminal, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::Refusal;
use crate::input::Input;
use crate::process::{self, Group};
use crate::screen::{Entry, Screen};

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
}

struct Turn {
    id: u64,
    group: Group,
}

struct App {
    events: Sender<Event>,
    screen: Screen,
    input: Input,
    turn: Option<Turn>,
    turns: u64,
}

pub fn run() -> Result<(), Refusal> {
    let workspace = workspace()?;
    if !stdin().is_terminal() || !stdout().is_terminal() {
        return Err("the conversation needs a terminal".to_string().into());
    }
    let (sender, events) = channel();
    watch_signals(sender.clone())?;
    let screen = Screen::open().map_err(|error| format!("the terminal cannot be used: {error}"))?;
    watch_terminal(sender.clone());
    let mut app = App {
        events: sender,
        screen,
        input: Input::default(),
        turn: None,
        turns: 0,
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
    /// Handles one event; `false` ends trellis.
    fn handle(&mut self, event: Event) -> bool {
        match event {
            Event::Close => return false,
            Event::Terminal(Terminal::Key(key)) if key.kind != KeyEventKind::Release => {
                return self.key(key);
            }
            Event::Terminal(Terminal::Paste(text)) => {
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
            Event::TurnEnded { .. } => self.turn_ended(),
        }
        true
    }

    fn is_running(&self, id: u64) -> bool {
        self.turn.as_ref().is_some_and(|turn| turn.id == id)
    }

    fn key(&mut self, key: KeyEvent) -> bool {
        let control = key.modifiers.contains(KeyModifiers::CONTROL);
        match (key.code, control) {
            (KeyCode::Char('d'), true) if self.input.is_empty() => return false,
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
                if let Some(prompt) = self.input.take() {
                    self.start_turn(&prompt);
                }
            }
            _ => {}
        }
        self.write(&[]);
        true
    }

    fn start_turn(&mut self, prompt: &str) {
        self.turns += 1;
        self.write(&[Entry::Prompt(prompt)]);
        match process::start_turn(self.turns, prompt, &[], &self.events) {
            Ok(group) => {
                self.turn = Some(Turn {
                    id: self.turns,
                    group,
                })
            }
            Err(error) => self.write(&[Entry::Failure(&error), Entry::Gap]),
        }
    }

    fn turn_ended(&mut self) {
        let mut turn = self.turn.take().expect("a turn is running");
        let status = turn.group.collect();
        if status.success() {
            self.write(&[Entry::Gap]);
        } else {
            self.write(&[Entry::Failure(&failure(status)), Entry::Gap]);
        }
    }

    fn status(&self) -> String {
        if self.turn.is_some() {
            "turn running"
        } else {
            "ready"
        }
        .to_string()
    }

    fn write(&mut self, entries: &[Entry]) {
        let status = self.status();
        self.screen.write(entries, &status, &self.input);
    }

    fn close(&mut self) {
        process::end(
            self.turn
                .take()
                .into_iter()
                .map(|turn| turn.group)
                .collect(),
            PATIENCE,
        );
    }
}
