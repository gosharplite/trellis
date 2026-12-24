//! Making foreign text safe to show, and measuring it.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const TAB: usize = 8;

/// One line of foreign text without anything a terminal would obey: escape sequences are taken out, tabs become
/// spaces, and what else could move the cursor or reverse the text is dropped or becomes a space.
pub fn clean(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        let after = &rest[c.len_utf8()..];
        rest = match c {
            '\x1b' => skip_escape(after),
            '\u{9b}' => skip_control(after),
            '\u{90}' | '\u{98}' | '\u{9d}'..='\u{9f}' => skip_string(after),
            _ => after,
        };
        match c {
            '\t' => {
                let column = width(&out);
                out.extend(std::iter::repeat_n(' ', TAB - column % TAB));
            }
            '\n' | '\r' | '\u{2028}' | '\u{2029}' => out.push(' '),
            '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' => {}
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out
}

/// What follows an escape character, without its sequence.
fn skip_escape(rest: &str) -> &str {
    match rest.chars().next() {
        Some('[') => skip_control(&rest[1..]),
        Some(']' | 'P' | 'X' | '^' | '_') => skip_string(&rest[1..]),
        _ => {
            // Intermediate characters and one final character; anything else is ordinary text.
            let body = rest.trim_start_matches(|c| (' '..='/').contains(&c));
            match body.chars().next() {
                Some(c) if ('0'..='~').contains(&c) => &body[1..],
                _ => rest,
            }
        }
    }
}

/// A control sequence: parameters, then one final character. A broken one ends where it breaks.
fn skip_control(rest: &str) -> &str {
    let body = rest.trim_start_matches(|c| (' '..='?').contains(&c));
    match body.chars().next() {
        Some(c) if ('@'..='~').contains(&c) => &body[1..],
        _ => body,
    }
}

/// A control string, up to its terminator. Without a terminator in the line the text is kept.
fn skip_string(rest: &str) -> &str {
    let ends = ["\x07", "\x1b\\", "\u{9c}"];
    let end = ends
        .iter()
        .filter_map(|end| Some(rest.find(end)? + end.len()))
        .min();
    &rest[end.unwrap_or(0)..]
}

/// Text of several lines on one, its line breaks shown.
pub fn one_line(text: &str) -> String {
    text.split('\n').map(clean).collect::<Vec<_>>().join("↵")
}

pub fn width(text: &str) -> usize {
    text.width()
}

/// The start of `text` that fits into `columns`.
pub fn fit(text: &str, columns: usize) -> &str {
    let mut used = 0;
    for (at, c) in text.char_indices() {
        used += c.width().unwrap_or(0);
        if used > columns {
            return &text[..at];
        }
    }
    text
}

/// `n` things, in words.
pub fn count(n: usize, name: &str) -> String {
    match n {
        1 => format!("1 {name}"),
        n => format!("{n} {name}s"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sequences_are_taken_out_and_their_text_is_kept() {
        assert_eq!(clean("a\x1b[2J\x1b[1;31mb\x1b[0m"), "ab");
        assert_eq!(clean("a\x1b]0;title\x07b\x1b]8;;http://x\x1b\\c"), "abc");
        assert_eq!(clean("a\x1b(Bb\x1bcd\u{9b}2Je"), "abde");
        assert_eq!(clean("tail\x1b"), "tail");
        assert_eq!(clean("a\x1b[池b"), "a池b");
        assert_eq!(clean("a\x1b]0;no end"), "a0;no end");
    }

    #[test]
    fn other_controls_do_not_reach_the_terminal() {
        assert_eq!(clean("10%\r20%"), "10% 20%");
        assert_eq!(clean("a\tb"), "a       b");
        assert_eq!(clean("a\x08\x07\0b\u{202e}c"), "abc");
    }

    #[test]
    fn fitting_counts_columns() {
        assert_eq!(fit("池塘abc", 5), "池塘a");
        assert_eq!(fit("池塘abc", 3), "池");
        assert_eq!(fit("abc", 9), "abc");
    }
}
