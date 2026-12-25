//! Reading Kotlin forward by hand, a few tokens at a time.

use super::{is_word, word_end};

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

    /// Passes the brackets that open here with all they hold, strings read as one piece; whether they close.
    pub(super) fn skip_brackets(&mut self, open: u8, close: u8) -> bool {
        let mut depth = 0_usize;
        let mut is_in_string = false;
        while let Some(byte) = self.current() {
            self.position += 1;
            match byte {
                b'\\' if is_in_string => self.position += 1,
                b'"' => is_in_string = !is_in_string,
                _ if is_in_string => {}
                _ if byte == open => depth += 1,
                _ if byte == close => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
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
const TYPE_KEYWORDS: [&str; 2] = ["class", "object"];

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
