//! Conversation, status line, input line.
//!
//! The conversation is written once and then belongs to the terminal's own scrollback. Only the last two rows, the
//! status line and the input line, are taken away and drawn again.
//!
//! Nothing here waits for the terminal. What is to be shown is handed to a thread that does the writing, so that a
//! terminal which does not read for a while holds up that thread and nobody else.

use std::io::{self, Write};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::Duration;

use crossterm::style::{Attribute, Color, Stylize};
use crossterm::{cursor, event, execute, queue, terminal};

use crate::input::Input;
use crate::text;

const MARK: &str = "› ";

/// A line of the conversation, by who speaks.
pub enum Entry<'a> {
    Title(&'a str),
    Hint(&'a str),
    Prompt(&'a str),
    Waiting(&'a str),
    Progress(&'a str),
    Reply(&'a str),
    Notice(&'a str),
    Failure(&'a str),
    Gap,
}

/// How long the end of trellis waits for a terminal to take what is still to be shown.
const LAST_WORDS: Duration = Duration::from_secs(2);

/// What the terminal is to get next, and what to do when it has taken it.
struct Piece {
    bytes: Vec<u8>,
    then: Option<Box<dyn FnOnce() + Send>>,
}

pub struct Screen {
    drawn: bool,
    /// To the thread that writes; closed to let it finish.
    pieces: Option<Sender<Piece>>,
    /// Closed by that thread when it has written everything it was given.
    written: Receiver<()>,
}

impl Screen {
    /// Takes the terminal over: keys come one by one, and pasted text comes marked.
    pub fn open() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let screen = Self::onto(io::stdout());
        execute!(io::stdout(), event::EnableBracketedPaste)?;
        Ok(screen)
    }

    /// A screen on whatever takes the bytes of a terminal.
    fn onto(mut terminal: impl Write + Send + 'static) -> Self {
        let (pieces, waiting) = channel::<Piece>();
        let (done, written) = channel();
        thread::spawn(move || {
            for piece in waiting {
                // A terminal that is gone cannot be written to; its end arrives as an event.
                let _ = terminal
                    .write_all(&piece.bytes)
                    .and_then(|()| terminal.flush());
                if let Some(then) = piece.then {
                    then();
                }
            }
            drop(done);
        });
        Screen {
            drawn: false,
            pieces: Some(pieces),
            written,
        }
    }

    /// Writes entries above the two rows.
    pub fn write(&mut self, entries: &[Entry], status: &str, input: &Input) {
        self.show(entries, status, input, None);
    }

    /// Writes entries above the two rows and does `then` when the terminal has taken them. This is how a line of a
    /// turn makes room for the next: not when it is handed over here, but when it is really on the screen.
    pub fn write_then(
        &mut self,
        entries: &[Entry],
        status: &str,
        input: &Input,
        then: impl FnOnce() + Send + 'static,
    ) {
        self.show(entries, status, input, Some(Box::new(then)));
    }

    fn show(
        &mut self,
        entries: &[Entry],
        status: &str,
        input: &Input,
        then: Option<Box<dyn FnOnce() + Send>>,
    ) {
        let mut out = Vec::new();
        let _ = self.erase(&mut out);
        for entry in entries {
            out.extend_from_slice(render(entry).replace('\n', "\r\n").as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        let _ = self.draw(&mut out, status, input);
        self.hand_over(out, then);
    }

    fn hand_over(&mut self, bytes: Vec<u8>, then: Option<Box<dyn FnOnce() + Send>>) {
        if let Some(pieces) = &self.pieces {
            let _ = pieces.send(Piece { bytes, then });
        }
    }

    fn erase(&mut self, out: &mut Vec<u8>) -> io::Result<()> {
        if std::mem::take(&mut self.drawn) {
            queue!(
                out,
                cursor::MoveToPreviousLine(1),
                terminal::Clear(terminal::ClearType::FromCursorDown)
            )?;
        }
        Ok(())
    }

    fn draw(&mut self, out: &mut Vec<u8>, status: &str, input: &Input) -> io::Result<()> {
        let columns = columns().max(4);
        // The last column stays free, so that neither row can wrap. The status line is no longer than its words: a
        // terminal that is made narrower wraps what stands, and the rows it adds would not be taken away.
        let status = format!("── {status} ──");
        let rule = text::fit(&status, columns - 1);
        let (line, column) = input.view(columns - 1 - text::width(MARK));
        write!(out, "{}\r\n{MARK}{line}\r", rule.attribute(Attribute::Dim))?;
        queue!(out, cursor::MoveRight((text::width(MARK) + column) as u16))?;
        self.drawn = true;
        Ok(())
    }
}

impl Drop for Screen {
    /// Gives the terminal back, with the cursor below the conversation.
    fn drop(&mut self) {
        let mut out = Vec::new();
        let _ = self.erase(&mut out);
        let _ = queue!(out, event::DisableBracketedPaste);
        self.hand_over(out, None);
        // The end waits for the terminal to take what was to be shown, but not for ever: a terminal that does not read
        // must not keep trellis from ending.
        drop(self.pieces.take());
        let _ = self.written.recv_timeout(LAST_WORDS);
        let _ = terminal::disable_raw_mode();
    }
}

/// The width of the terminal. The library's own function starts a program when the terminal does not answer, and that for
/// every line that is still written after a terminal has gone.
fn columns() -> usize {
    match rustix::termios::tcgetwinsize(io::stdout()) {
        Ok(size) if size.ws_col > 0 => size.ws_col.into(),
        _ => 80,
    }
}

/// An entry as the terminal gets it. All text in it is made safe here, and only here.
fn render(entry: &Entry) -> String {
    match entry {
        Entry::Title(line) => text::clean(line).bold().to_string(),
        Entry::Hint(line) | Entry::Progress(line) => {
            text::clean(line).attribute(Attribute::Dim).to_string()
        }
        Entry::Prompt(prompt) => {
            let lines: Vec<String> = prompt.split('\n').map(text::clean).collect();
            format!("{MARK}{}", lines.join("\n  ")).bold().to_string()
        }
        Entry::Waiting(prompt) => format!("… waiting: {}", text::one_line(prompt)),
        Entry::Reply(line) => text::clean(line),
        Entry::Notice(line) => format!("{} {}", "◆".with(Color::Cyan), text::one_line(line)),
        Entry::Failure(line) => format!("{} {}", "✗".with(Color::Red), text::one_line(line)),
        Entry::Gap => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{SyncSender, sync_channel};

    use super::*;

    /// A terminal that takes nothing until somebody reads.
    struct Slow(SyncSender<Vec<u8>>);

    impl Write for Slow {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let _ = self.0.send(bytes.to_vec());
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_line_counts_as_shown_when_the_terminal_has_taken_it_and_nobody_waits_for_that() {
        let (terminal, read) = sync_channel(0);
        let mut screen = Screen::onto(Slow(terminal));
        let shown = Arc::new(AtomicBool::new(false));
        let flag = shown.clone();
        // Returns although the terminal takes nothing: the caller is not held up.
        screen.write_then(
            &[Entry::Reply("a line")],
            "ready",
            &Input::default(),
            move || {
                flag.store(true, Ordering::SeqCst);
            },
        );
        thread::sleep(Duration::from_millis(300));
        assert!(!shown.load(Ordering::SeqCst), "shown before it was taken");
        let taken = read.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!(String::from_utf8_lossy(&taken).contains("a line"));
        for _ in 0..100 {
            if shown.load(Ordering::SeqCst) {
                break;
            }
            thread::sleep(Duration::from_millis(10));
        }
        assert!(shown.load(Ordering::SeqCst), "not shown after it was taken");
        // The end does not wait for ever for a terminal that takes nothing more.
        let began = std::time::Instant::now();
        drop(read);
        drop(screen);
        assert!(began.elapsed() < LAST_WORDS + Duration::from_secs(1));
    }
}
