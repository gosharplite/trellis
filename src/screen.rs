//! Conversation, status line, input line.
//!
//! The conversation is written once and then belongs to the terminal's own scrollback. Only the last two rows, the
//! status line and the input line, are taken away and drawn again.

use std::io::{self, Write};

use crossterm::style::{Attribute, Color, Stylize};
use crossterm::{cursor, event, execute, queue, terminal};

use crate::input::Input;
use crate::text;

const MARK: &str = "› ";
const RULE: usize = 68;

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

pub struct Screen {
    drawn: bool,
}

impl Screen {
    /// Takes the terminal over: keys come one by one, and pasted text comes marked.
    pub fn open() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let screen = Screen { drawn: false };
        execute!(io::stdout(), event::EnableBracketedPaste)?;
        Ok(screen)
    }

    /// Writes entries above the two rows. A terminal that is gone cannot be written to; its end arrives as an event.
    pub fn write(&mut self, entries: &[Entry], status: &str, input: &Input) {
        let mut out = Vec::new();
        let _ = self.erase(&mut out);
        for entry in entries {
            out.extend_from_slice(render(entry).replace('\n', "\r\n").as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        let _ = self.draw(&mut out, status, input);
        let _ = io::stdout()
            .write_all(&out)
            .and_then(|()| io::stdout().flush());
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
        let columns = terminal::size()
            .map_or(80, |(columns, _)| columns as usize)
            .max(4);
        // The last column stays free, so that neither row can wrap.
        let mut rule = text::fit(&format!("── {status} "), columns - 1).to_string();
        rule.extend(std::iter::repeat_n(
            '─',
            RULE.min(columns - 1).saturating_sub(text::width(&rule)),
        ));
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
        let _ = io::stdout()
            .write_all(&out)
            .and_then(|()| io::stdout().flush());
        let _ = terminal::disable_raw_mode();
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
