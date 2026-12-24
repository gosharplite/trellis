//! The input line.

use unicode_width::UnicodeWidthChar;

/// What the operator is typing, and where the cursor is.
#[derive(Default)]
pub struct Input {
    text: Vec<char>,
    cursor: usize,
}

impl Input {
    /// Inserts typed or pasted text. Line breaks and tabs stay; other control characters cannot be part of a prompt.
    pub fn insert(&mut self, text: &str) {
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let new: Vec<char> = text
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .collect();
        let count = new.len();
        self.text.splice(self.cursor..self.cursor, new);
        self.cursor += count;
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// How long the text is as a prompt: in bytes, as `tellme` counts what it reads.
    pub fn bytes(&self) -> usize {
        self.text.iter().map(|c| c.len_utf8()).sum()
    }

    /// Takes the text away for sending. Nothing but blanks is not a prompt.
    pub fn take(&mut self) -> Option<String> {
        self.cursor = 0;
        let text: String = std::mem::take(&mut self.text).into_iter().collect();
        (!text.trim().is_empty()).then_some(text)
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.text.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.text.len();
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.text.remove(self.cursor);
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.text.len() {
            self.text.remove(self.cursor);
        }
    }

    pub fn delete_to_start(&mut self) {
        self.text.drain(..self.cursor);
        self.cursor = 0;
    }

    pub fn delete_to_end(&mut self) {
        self.text.truncate(self.cursor);
    }

    pub fn delete_word(&mut self) {
        let before = &self.text[..self.cursor];
        let word_end = before
            .iter()
            .rposition(|c| !c.is_whitespace())
            .map_or(0, |at| at + 1);
        let start = before[..word_end]
            .iter()
            .rposition(|c| c.is_whitespace())
            .map_or(0, |at| at + 1);
        self.text.drain(start..self.cursor);
        self.cursor = start;
    }

    /// The part of the line around the cursor that fits into `columns`, and the cursor's column in it.
    pub fn view(&self, columns: usize) -> (String, usize) {
        let shown = |c: &char| match c {
            '\n' => '↵',
            '\t' => ' ',
            c => *c,
        };
        let size = |c: &char| shown(c).width().unwrap_or(0);
        // The cursor needs a column of its own.
        let mut room = columns.saturating_sub(1);
        let mut start = self.cursor;
        let mut column = 0;
        while start > 0 && size(&self.text[start - 1]) <= room {
            start -= 1;
            room -= size(&self.text[start]);
            column += size(&self.text[start]);
        }
        let mut end = self.cursor;
        while end < self.text.len() && size(&self.text[end]) <= room {
            room -= size(&self.text[end]);
            end += 1;
        }
        (self.text[start..end].iter().map(shown).collect(), column)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_prompt_is_measured_in_bytes_not_in_characters() {
        let mut input = Input::default();
        input.insert("pump 池塘");
        // Five of one byte, two of three.
        assert_eq!(input.bytes(), 11);
        input.insert("\n");
        assert_eq!(input.bytes(), 12);
    }

    fn typed(text: &str) -> Input {
        let mut input = Input::default();
        input.insert(text);
        input
    }

    #[test]
    fn the_text_is_edited_at_the_cursor() {
        let mut input = typed("water the rses");
        for _ in 0..3 {
            input.left();
        }
        input.insert("o");
        input.home();
        input.delete();
        input.insert("W");
        input.end();
        input.backspace();
        assert_eq!(input.take().as_deref(), Some("Water the rose"));
        assert!(input.is_empty());
    }

    #[test]
    fn words_and_ends_are_deleted() {
        let mut input = typed("water the  roses ");
        input.delete_word();
        assert_eq!(input.view(40).0, "water the  ");
        input.delete_word();
        assert_eq!(input.view(40).0, "water ");
        input.home();
        input.right();
        input.delete_to_end();
        assert_eq!(input.view(40).0, "w");
        input.delete_to_start();
        assert!(input.is_empty());
        input.delete_word();
        assert!(input.is_empty());
    }

    #[test]
    fn blanks_are_no_prompt_and_other_text_is_sent_as_it_is() {
        assert_eq!(typed(" \n ").take(), None);
        assert_eq!(
            typed(" a\r\nb\rc\x1b\0 ").take().as_deref(),
            Some(" a\nb\nc ")
        );
    }

    #[test]
    fn a_long_line_is_shown_around_the_cursor() {
        let mut input = typed("池塘的水泵abc");
        assert_eq!(input.view(6), ("水泵abc"[3..].to_string(), 5));
        input.home();
        assert_eq!(input.view(6), ("池塘".to_string(), 0));
        assert_eq!(typed("a\nb").view(9), ("a↵b".to_string(), 3));
    }
}
