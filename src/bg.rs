//! `trellis bg` and the connection to the running trellis.
//!
//! The running trellis listens on a socket in a private folder; its turns, and their jobs, find it by the
//! environment. A request is one line of JSON, and so is its answer.

use std::env;
use std::ffi::OsString;
use std::fs::Permissions;
use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tempfile::TempDir;

use crate::Refusal;
use crate::app::Event;

/// The name of the environment variable with the socket's path.
pub const SOCKET: &str = "TRELLIS_SOCKET";

/// How long a connection may take to say what it wants.
const REQUEST_TIME: Duration = Duration::from_secs(5);

/// A command for the background, with the place and the environment of its caller.
#[derive(Serialize, Deserialize)]
pub struct Request {
    pub command: Vec<OsString>,
    pub folder: OsString,
    pub environment: Vec<(OsString, OsString)>,
}

/// The number of the new job, or why there is none.
pub type Answer = Result<u32, String>;

/// Asks the running trellis for a job and prints its number.
pub fn request(command: Vec<OsString>) -> Result<(), Refusal> {
    let unreachable = "no trellis can be reached from here; nothing was started";
    let socket = env::var_os(SOCKET).ok_or(unreachable.to_string())?;
    let stream = UnixStream::connect(socket).map_err(|_| unreachable.to_string())?;
    let folder = env::current_dir()
        .map_err(|error| format!("the current folder cannot be used: {error}"))?;
    let request = Request {
        command,
        folder: folder.into(),
        environment: env::vars_os().collect(),
    };
    let answer =
        exchange(stream, &request).map_err(|error| format!("trellis did not answer: {error}"))?;
    println!("job {} started", answer?);
    Ok(())
}

fn exchange(mut stream: UnixStream, request: &Request) -> io::Result<Answer> {
    write_line(&mut stream, request)?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer)?;
    Ok(serde_json::from_str(&answer)?)
}

fn write_line(stream: &mut UnixStream, value: &impl Serialize) -> io::Result<()> {
    let mut line = serde_json::to_vec(value)?;
    line.push(b'\n');
    stream.write_all(&line)
}

/// A caller that waits for its answer.
pub struct Caller(UnixStream);

impl Caller {
    pub fn answer(mut self, answer: &Answer) {
        // A caller that has gone away does not change what has happened.
        let _ = write_line(&mut self.0, answer);
    }
}

/// The place where a running trellis takes requests. It goes away with the value.
pub struct Listener {
    folder: TempDir,
}

impl Listener {
    pub fn open(events: Sender<Event>) -> io::Result<Self> {
        let folder = tempfile::Builder::new()
            .prefix("trellis-")
            .permissions(Permissions::from_mode(0o700))
            .tempdir()?;
        let listener = Listener { folder };
        let socket = UnixListener::bind(listener.socket())?;
        thread::spawn(move || {
            for stream in socket.incoming().flatten() {
                let events = events.clone();
                thread::spawn(move || {
                    if let Ok(event) = receive(stream) {
                        let _ = events.send(event);
                    }
                });
            }
        });
        Ok(listener)
    }

    pub fn socket(&self) -> PathBuf {
        self.folder.path().join("socket")
    }
}

fn receive(stream: UnixStream) -> io::Result<Event> {
    stream.set_read_timeout(Some(REQUEST_TIME))?;
    stream.set_write_timeout(Some(REQUEST_TIME))?;
    let mut line = String::new();
    BufReader::new(&stream).read_line(&mut line)?;
    let request: Request = serde_json::from_str(&line)?;
    if request.command.is_empty() {
        return Err(io::ErrorKind::InvalidData.into());
    }
    Ok(Event::JobRequested {
        request,
        caller: Caller(stream),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn the_way_to_a_running_trellis_is_closed_to_other_users() {
        let (events, _) = std::sync::mpsc::channel();
        let listener = Listener::open(events).unwrap();
        let folder = listener.socket().parent().unwrap().to_path_buf();
        assert_eq!(
            fs::metadata(&folder).unwrap().permissions().mode() & 0o777,
            0o700
        );
        drop(listener);
        assert!(!folder.exists());
    }
}
