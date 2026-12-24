//! trellis — the long-lived process around `tellme` turns.

mod app;
mod bg;
mod input;
mod process;
mod queue;
mod screen;
mod state;
mod text;
mod wake;

use std::ffi::OsString;
use std::io::Write;
use std::process::ExitCode;

const HELP: &str = "\
trellis - a conversation with tellme, and background jobs that report by themselves

Usage:
  trellis                  open the conversation on the workspace named by TELL_ME_HOME
  trellis bg COMMAND...    start COMMAND as a background job of the running trellis (used by the agent);
                           a single argument is run by the shell: trellis bg 'make && make test'
  trellis --help | --version

Keys: Enter sends, Ctrl+C clears the line, Ctrl+D on an empty line leaves.
A job ends with its trellis. Its output is in WORKSPACE/.trellis/jobs/NUMBER.log.
";

/// A refusal: one line for the operator or the agent, and the exit code.
pub struct Refusal {
    pub code: u8,
    pub message: String,
}

impl Refusal {
    /// Something the caller got wrong on the command line.
    fn usage(message: &str) -> Self {
        Refusal {
            code: 2,
            message: format!("{message} (see trellis --help)"),
        }
    }
}

impl From<String> for Refusal {
    fn from(message: String) -> Self {
        Refusal { code: 1, message }
    }
}

fn run(arguments: Vec<OsString>) -> Result<(), Refusal> {
    let first = arguments
        .first()
        .map(|argument| argument.to_string_lossy().into_owned());
    match first.as_deref() {
        None => app::run(),
        Some("--help" | "-h") => {
            print!("{HELP}");
            Ok(())
        }
        Some("--version" | "-V") => {
            println!("trellis {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some("bg") => {
            let mut command = arguments[1..].to_vec();
            match command.first().and_then(|argument| argument.to_str()) {
                Some("--help" | "-h") => {
                    print!("{HELP}");
                    return Ok(());
                }
                Some("--") => drop(command.remove(0)),
                _ => {}
            }
            if command.is_empty() {
                return Err(Refusal::usage("bg needs a command"));
            }
            bg::request(command)
        }
        // Not for a person: trellis starts itself like this, once for every job.
        Some(process::COPY) => match &arguments[1..] {
            [log] => Ok(process::copy_output(std::path::Path::new(log))?),
            _ => Err(Refusal::usage("copy-output needs one file")),
        },
        Some(other) => Err(Refusal::usage(&format!("unknown argument {other:?}"))),
    }
}

fn main() -> ExitCode {
    match run(std::env::args_os().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(refusal) => {
            // Not `eprintln!`: it panics when nobody listens any more, and the copying of a job's output can outlive the
            // trellis that listened to it.
            let _ = writeln!(std::io::stderr(), "trellis: {}", refusal.message);
            ExitCode::from(refusal.code)
        }
    }
}
