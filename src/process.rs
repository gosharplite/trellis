//! Starting and ending turns and jobs.

use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{Pid, Signal, WaitId, WaitIdOptions, kill_process_group, waitid};

use crate::app::Event;
use crate::bg::Request;

/// How long the output of a turn may still arrive after the turn has ended.
const LAST_OUTPUT: Duration = Duration::from_millis(500);

/// A child with a process group of its own.
///
/// Its waiting thread only watches; the process is collected by the loop. Until then its number cannot be given to
/// another process, so a signal to the group never hits a stranger.
pub struct Group {
    child: Child,
}

impl Group {
    fn spawn(command: &mut Command) -> Result<Self, String> {
        let program = command.get_program().to_string_lossy().into_owned();
        let child = command.stdin(Stdio::null()).process_group(0).spawn();
        child
            .map(|child| Group { child })
            .map_err(|error| format!("cannot start {program}: {error}"))
    }

    fn pid(&self) -> Pid {
        Pid::from_child(&self.child)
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
pub fn start_turn(
    id: u64,
    prompt: &str,
    extra: &[(&str, OsString)],
    events: &Sender<Event>,
) -> Result<Group, String> {
    let mut command = Command::new("tellme");
    command
        .args(["-r", "--", prompt])
        .envs(extra.iter().map(|(name, value)| (name, value)));
    let mut group = Group::spawn(command.stdout(Stdio::piped()).stderr(Stdio::piped()))?;
    let (open, closed) = channel::<()>();
    let reply = group.child.stdout.take().expect("a pipe");
    let progress = group.child.stderr.take().expect("a pipe");
    read_lines(reply, events.clone(), open.clone(), move |line| {
        Event::Reply { turn: id, line }
    });
    read_lines(progress, events.clone(), open, move |line| {
        Event::Progress { turn: id, line }
    });
    let (pid, events) = (group.pid(), events.clone());
    thread::spawn(move || {
        watch(pid);
        // Nothing is ever sent: the channel closes when both readers have reached the end.
        let _ = closed.recv_timeout(LAST_OUTPUT);
        let _ = events.send(Event::TurnEnded { turn: id });
    });
    Ok(group)
}

/// Runs what a caller wants in the background, all of its output going to `log`.
pub fn start_job(
    number: u32,
    request: &Request,
    log: File,
    events: &Sender<Event>,
) -> Result<Group, String> {
    // One argument is a line for the shell; several are a program and its arguments.
    let mut command = match &request.command[..] {
        [line] => {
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
    let errors = log
        .try_clone()
        .map_err(|error| format!("the output file cannot be used: {error}"))?;
    let group = Group::spawn(
        command
            .current_dir(&request.folder)
            .stdout(log)
            .stderr(errors),
    )?;
    let (pid, events) = (group.pid(), events.clone());
    thread::spawn(move || {
        watch(pid);
        let _ = events.send(Event::JobEnded { number });
    });
    Ok(group)
}

/// A command as it could be typed: words with other than plain characters are quoted.
pub fn command_line(words: &[OsString]) -> String {
    if let [line] = words {
        return line.to_string_lossy().into_owned();
    }
    let plain = |c: char| c.is_alphanumeric() || "_-+=:,./@%".contains(c);
    let quoted = words.iter().map(|word| match word.to_string_lossy() {
        word if !word.is_empty() && word.chars().all(plain) => word.into_owned(),
        word => format!("'{}'", word.replace('\'', r"'\''")),
    });
    quoted.collect::<Vec<_>>().join(" ")
}

fn read_lines(
    from: impl Read + Send + 'static,
    events: Sender<Event>,
    open: Sender<()>,
    event: impl Fn(String) -> Event + Send + 'static,
) {
    thread::spawn(move || {
        let mut from = BufReader::new(from);
        let mut line = Vec::new();
        while from.read_until(b'\n', &mut line).is_ok_and(|read| read > 0) {
            let text = String::from_utf8_lossy(&line);
            let _ = events.send(event(text.trim_end_matches(['\n', '\r']).to_string()));
            line.clear();
        }
        drop(open);
    });
}

/// Ends groups: asked first, then forced after `patience`.
pub fn end(mut groups: Vec<Group>, patience: Duration) {
    for group in &groups {
        group.signal(Signal::TERM);
    }
    let end = Instant::now() + patience;
    loop {
        // A group is gone when its leader has been collected and nobody else is left in it.
        groups.retain_mut(|group| {
            group.ended();
            rustix::process::test_kill_process_group(group.pid()).is_ok()
        });
        if groups.is_empty() || Instant::now() >= end {
            break;
        }
        thread::sleep(Duration::from_millis(20));
    }
    for mut group in groups {
        group.signal(Signal::KILL);
        let _ = group.child.wait();
    }
}

#[cfg(test)]
mod tests {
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
}
