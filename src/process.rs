//! Starting and ending turns and jobs.

use std::ffi::OsString;
use std::fs::File;
use std::io::{BufRead, BufReader, Read};
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::thread;
use std::time::{Duration, Instant};

use rustix::process::{
    Pid, Signal, WaitId, WaitIdOptions, getpgrp, getsid, kill_process_group,
    test_kill_process_group, waitid,
};

use crate::app::Event;
use crate::bg::Request;

/// After a turn has ended its output is read on until nothing has come for this long ...
const LAST_OUTPUT: Duration = Duration::from_millis(500);

/// ... but no longer than this: a process the turn left behind may go on writing.
const LAST_OUTPUT_LIMIT: Duration = Duration::from_secs(5);

/// How many lines of a turn may wait for the loop. The limit slows a turn that writes faster than the screen shows, so
/// that keys and the end of the terminal never wait behind more than this.
const WAITING_LINES: usize = 256;

/// A line longer than this is passed on in parts.
const LONGEST_LINE: u64 = 64 * 1024;

/// How long the groups of what is running have before the groups made by their children are asked to end too. `tellme`
/// ends the commands it runs by itself, and notes them in its history.
const OWN_CLEANING: Duration = Duration::from_millis(300);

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
/// The receiver is to be read once for every line that has been shown.
pub fn start_turn(
    id: u64,
    prompt: &str,
    extra: &[(&str, OsString)],
    events: &Sender<Event>,
) -> Result<(Group, Receiver<()>), String> {
    let mut command = Command::new("tellme");
    command
        .args(["-r", "--", prompt])
        .envs(extra.iter().map(|(name, value)| (name, value)));
    let mut group = Group::spawn(command.stdout(Stdio::piped()).stderr(Stdio::piped()))?;
    let (open, closed) = channel::<()>();
    let lines = Arc::new(AtomicUsize::new(0));
    let (room, shown) = sync_channel(WAITING_LINES);
    let reply = group.child.stdout.take().expect("a pipe");
    let progress = group.child.stderr.take().expect("a pipe");
    read_lines(
        reply,
        events.clone(),
        (open.clone(), lines.clone(), room.clone()),
        move |line| Event::Reply { turn: id, line },
    );
    read_lines(
        progress,
        events.clone(),
        (open, lines.clone(), room),
        move |line| Event::Progress { turn: id, line },
    );
    let (pid, events) = (group.pid(), events.clone());
    thread::spawn(move || {
        watch(pid);
        let end = Instant::now() + LAST_OUTPUT_LIMIT;
        let mut seen = lines.load(Ordering::SeqCst);
        // Nothing is ever sent: the channel closes when both readers have reached the end.
        while closed.recv_timeout(LAST_OUTPUT) == Err(RecvTimeoutError::Timeout) {
            let now = lines.load(Ordering::SeqCst);
            if now == seen || Instant::now() > end {
                break;
            }
            seen = now;
        }
        let _ = events.send(Event::TurnEnded { turn: id });
    });
    Ok((group, shown))
}

/// Runs what a caller wants in the background, all of its output going to `log`.
pub fn start_job(
    number: u32,
    request: &Request,
    log: File,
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

fn read_lines(
    from: impl Read + Send + 'static,
    events: Sender<Event>,
    (open, lines, room): (Sender<()>, Arc<AtomicUsize>, SyncSender<()>),
    event: impl Fn(String) -> Event + Send + 'static,
) {
    thread::spawn(move || {
        let mut from = BufReader::new(from);
        let mut line = Vec::new();
        while (&mut from)
            .take(LONGEST_LINE)
            .read_until(b'\n', &mut line)
            .is_ok_and(|read| read > 0)
        {
            // Without a turn that wants them, lines are read and dropped, so that their writer does not get stuck.
            if room.send(()).is_ok() {
                let text = String::from_utf8_lossy(&line);
                let _ = events.send(event(text.trim_end_matches(['\n', '\r']).to_string()));
            }
            lines.fetch_add(1, Ordering::SeqCst);
            line.clear();
        }
        drop(open);
    });
}

fn exists(group: Pid) -> bool {
    test_kill_process_group(group).is_ok()
}

/// The groups that processes of an ended child still live in.
#[derive(Default)]
pub struct Leftovers(Vec<Pid>);

impl Leftovers {
    /// Remembers the group of a child that has been collected, if somebody is left in it.
    pub fn note(&mut self, group: &Group) {
        self.0.push(group.pid());
        self.0.retain(|group| exists(*group));
    }
}

/// One process of the system: its number, its parent's and its group's.
type Process = [i32; 3];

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
        .filter_map(|line| numbers(line)?.try_into().ok())
        .collect()
}

/// The groups besides `groups` that belong to what trellis has started: those of descendants, and leftovers. A number
/// remembered as a leftover may meanwhile be somebody else's; a group of trellis's own is in its session.
fn other_groups(groups: &[Group], left: &Leftovers) -> Vec<Pid> {
    let all = processes();
    let own: Vec<i32> = groups
        .iter()
        .map(|group| group.pid().as_raw_nonzero().get())
        .collect();
    let mut family = own.clone();
    let mut known = 0;
    while known < family.len() {
        let parent = family[known];
        family.extend(
            all.iter()
                .filter(|[_, of, _]| *of == parent)
                .map(|[pid, ..]| *pid),
        );
        known += 1;
    }
    let session = getsid(None).ok();
    let is_ours = |[pid, _, group]: &&Process| {
        family.contains(pid)
            || (left
                .0
                .iter()
                .any(|left| left.as_raw_nonzero().get() == *group)
                && Pid::from_raw(*pid).is_some_and(|pid| getsid(Some(pid)).ok() == session))
    };
    let mut others: Vec<i32> = all
        .iter()
        .filter(is_ours)
        .map(|[.., group]| *group)
        .collect();
    others.sort_unstable();
    others.dedup();
    let trellis = getpgrp().as_raw_nonzero().get();
    others.retain(|group| *group > 1 && *group != trellis && !own.contains(group));
    others.into_iter().filter_map(Pid::from_raw).collect()
}

/// Ends everything that is still there: asked first, then forced after `patience`.
pub fn end(mut groups: Vec<Group>, left: &Leftovers, patience: Duration) {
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

    /// Runs a shell line in a group of its own and gives the number it prints.
    fn shell(line: &str) -> (Group, i32) {
        let mut group = Group::spawn(
            Command::new("bash")
                .arg("-c")
                .arg(line)
                .stdout(Stdio::piped()),
        )
        .unwrap();
        let mut number = String::new();
        BufReader::new(group.child.stdout.take().unwrap())
            .read_line(&mut number)
            .unwrap();
        (group, number.trim().parse().unwrap())
    }

    fn is_alive(pid: i32) -> bool {
        processes().iter().any(|[other, ..]| *other == pid)
    }

    #[test]
    fn a_group_made_by_a_child_ends_too() {
        let (group, inner) = shell("set -m; sleep 61 & echo $!; wait");
        assert!(is_alive(inner));
        end(vec![group], &Leftovers::default(), Duration::from_secs(2));
        assert!(!is_alive(inner));
    }

    #[test]
    fn what_an_ended_child_left_behind_ends_too() {
        let (mut group, inner) = shell("sleep 62 & echo $!");
        group.collect();
        let mut left = Leftovers::default();
        left.note(&group);
        assert!(is_alive(inner));
        end(Vec::new(), &left, Duration::from_secs(2));
        assert!(!is_alive(inner));
    }

    #[test]
    fn what_does_not_listen_is_forced_to_end() {
        let (group, inner) = shell("trap '' TERM; echo $$; while :; do sleep 0.1; done");
        end(
            vec![group],
            &Leftovers::default(),
            Duration::from_millis(300),
        );
        assert!(!is_alive(inner));
    }

    #[test]
    fn a_turn_that_writes_without_end_waits_for_the_screen() {
        use std::os::unix::fs::PermissionsExt;
        let folder = tempfile::tempdir().unwrap();
        let program = folder.path().join("tellme");
        std::fs::write(&program, "#!/bin/sh\nexec /usr/bin/yes\n").unwrap();
        std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o700)).unwrap();
        let (sender, events) = channel();
        let path = [("PATH", folder.path().into())];
        let (group, shown) = start_turn(1, "x", &path, &sender).unwrap();
        let next = || events.recv_timeout(Duration::from_millis(300)).ok();
        let arrived = || std::iter::from_fn(next).take(1000).count();
        assert_eq!(arrived(), WAITING_LINES);
        shown.recv().unwrap();
        assert_eq!(arrived(), 1);
        end(vec![group], &Leftovers::default(), Duration::from_secs(2));
    }
}
