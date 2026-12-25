//! Reading Kotlin forward by hand, a few tokens at a time.

use super::{is_word, word_end};

const RAW_QUOTES: &str = "\"\"\"";
const QUOTE: &str = "\"";

/// Words that cannot stand in a class header, so the class before them has no body.
const DECLARATIONS: [&str; 7] = [
    "class",
    "fun",
    "interface",
    "object",
    "typealias",
    "val",
    "var",
];

/// A place in the text that moves forward over it.
pub(super) struct Scanner<'t> {
    pub(super) text: &'t str,
    pub(super) position: usize,
    /// The line break characters passed as white space.
    pub(super) breaks: Vec<usize>,
}

impl<'t> Scanner<'t> {
    pub(super) fn new(text: &'t str, position: usize) -> Self {
        Self {
            text,
            position,
            breaks: Vec::new(),
        }
    }

    pub(super) fn current(&self) -> Option<u8> {
        self.text.as_bytes().get(self.position).copied()
    }

    pub(super) fn skip_space(&mut self) {
        while let Some(byte) = self.current().filter(u8::is_ascii_whitespace) {
            if matches!(byte, b'\r' | b'\n') {
                self.breaks.push(self.position);
            }
            self.position += 1;
        }
    }

    pub(super) fn word(&mut self) -> &'t str {
        let start = self.position;
        self.position = word_end(self.text.as_bytes(), start);
        self.text.get(start..self.position).unwrap_or_default()
    }

    fn starts_with(&self, start: &str) -> bool {
        let rest = self.text.as_bytes().get(self.position..);
        rest.is_some_and(|bytes| bytes.starts_with(start.as_bytes()))
    }

    /// Moves right after the next `end`, or to the end of the text.
    fn skip_past(&mut self, end: &str) {
        let rest = self.text.get(self.position..).unwrap_or_default();
        self.position += rest.find(end).map_or(rest.len(), |found| found + end.len());
    }

    /// Passes the string that opens here; how many `$` start a template in it depends on the `prefix` before it.
    pub(super) fn skip_string(&mut self, prefix: usize) {
        let quotes = if self.starts_with(RAW_QUOTES) {
            RAW_QUOTES
        } else {
            QUOTE
        };
        let is_raw = quotes == RAW_QUOTES;
        self.position += quotes.len();
        let mut dollars = 0_usize;
        while let Some(byte) = self.current() {
            if self.starts_with(quotes) {
                self.position += quotes.len();
                // Quotes right before the closing ones are text
                while is_raw && self.current() == Some(b'"') {
                    self.position += 1;
                }
                return;
            }
            let is_template = byte == b'{' && dollars >= prefix;
            dollars = if byte == b'$' { dollars + 1 } else { 0 };
            match byte {
                b'\\' if !is_raw => self.position += 2,
                b'\n' if !is_raw => return,
                _ if is_template => {
                    self.skip_brackets(b'{', b'}');
                }
                _ => self.position += 1,
            }
        }
    }

    /// Passes the quoted character or name that opens here, on its line.
    fn skip_quoted(&mut self, quote: u8) {
        self.position += 1;
        while let Some(byte) = self.current().filter(|byte| *byte != b'\n') {
            self.position += if byte == b'\\' { 2 } else { 1 };
            if byte == quote {
                return;
            }
        }
    }

    /// Passes one piece of code: a comment, a string, a quoted character or name, an arrow or a single byte.
    pub(super) fn skip_piece(&mut self) {
        match self.current() {
            Some(b'"') => self.skip_string(1),
            Some(quote @ (b'\'' | b'`')) => self.skip_quoted(quote),
            Some(b'/') if self.starts_with("//") => self.skip_past("\n"),
            Some(b'/') if self.starts_with("/*") => self.skip_past("*/"),
            Some(b'-') if self.starts_with("->") => self.position += 2,
            _ => self.position += 1,
        }
    }

    /// Passes the brackets that open here with all they hold; whether they close.
    pub(super) fn skip_brackets(&mut self, open: u8, close: u8) -> bool {
        let mut depth = 0_usize;
        while let Some(byte) = self.current() {
            self.skip_piece();
            if byte == open {
                depth += 1;
            } else if byte == close {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return true;
                }
            }
        }
        false
    }

    /// The next word of the class header the scanner stands in, with its offset. `None` where the header ends, which
    /// is at its body when that has one.
    pub(super) fn header_word(&mut self) -> Option<(usize, &'t str)> {
        loop {
            self.skip_space();
            match self.current()? {
                b'/' if self.starts_with("//") || self.starts_with("/*") => self.skip_piece(),
                b'(' if !self.skip_brackets(b'(', b')') => return None,
                b'<' if !self.skip_brackets(b'<', b'>') => return None,
                b'(' | b'<' => {}
                b':' | b',' | b'.' | b'?' | b'@' => self.position += 1,
                _ => break,
            }
        }
        let start = self.position;
        let word = self.word();
        let is_part = !word.is_empty() && !DECLARATIONS.contains(&word);
        is_part.then_some((start, word))
    }

    /// Passes `@Name(..)`; whether it was read whole.
    pub(super) fn skip_annotation(&mut self) -> bool {
        self.position += 1;
        while self
            .current()
            .is_some_and(|byte| is_word(byte) || matches!(byte, b'.' | b':'))
        {
            self.position += 1;
        }
        self.current() != Some(b'(') || self.skip_brackets(b'(', b')')
    }
}

/// The words a type is declared with; its name comes next.
const TYPE_KEYWORDS: [&str; 3] = ["class", "interface", "object"];

/// The offsets right after each word that declares a type, where white space and its name follow.
pub(super) fn class_names(text: &str) -> impl Iterator<Item = usize> + '_ {
    let bytes = text.as_bytes();
    TYPE_KEYWORDS.into_iter().flat_map(move |keyword| {
        text.match_indices(keyword).filter_map(move |(start, _)| {
            let end = start + keyword.len();
            let before = start.checked_sub(1).and_then(|index| bytes.get(index));
            let is_word = before.is_none_or(u8::is_ascii_whitespace)
                && bytes.get(end).is_some_and(u8::is_ascii_whitespace);
            // A line break taken away after `// class` would move code into the comment
            let line = text
                .get(..start)
                .and_then(|above| above.lines().next_back());
            let is_in_comment = line.is_some_and(|line| line.contains("//"));
            (is_word && !is_in_comment).then_some(end)
        })
    })
}
