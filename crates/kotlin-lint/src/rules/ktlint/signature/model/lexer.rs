//! Splits Kotlin text into leaves and pairs the brackets.

use super::leaves::{Kind, Leaf};

/// Operators of more than one character, longest first.
const OPERATORS: [&str; 22] = [
    "===", "!==", "..<", "->", "::", "?.", "?:", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=",
    "*=", "/=", "%=", "..", "++", "--", "!!",
];

const TEMPLATE_OPEN: &str = "${";
const RAW_QUOTE: &str = "\"\"\"";

/// About how many bytes a leaf takes, to size the list.
const BYTES_PER_LEAF: usize = 3;

/// What the reader is inside of.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Code,
    Line,
    Raw,
}

/// The leaves of `text`, in order, covering all of it.
pub(super) fn split(text: &str) -> Vec<Leaf> {
    let mut lexer = Lexer {
        text,
        cursor: 0,
        mode: Mode::Code,
        suspended: Vec::new(),
        open: Vec::new(),
        leaves: Vec::with_capacity(text.len() / BYTES_PER_LEAF),
    };
    while lexer.cursor < text.len() {
        match lexer.mode {
            Mode::Code => lexer.read_code(),
            Mode::Line | Mode::Raw => lexer.read_string(),
        }
    }
    lexer.leaves
}

struct Lexer<'a> {
    text: &'a str,
    cursor: usize,
    mode: Mode,
    /// The strings around the template that is being read.
    suspended: Vec<Mode>,
    /// The brackets not closed yet.
    open: Vec<usize>,
    leaves: Vec<Leaf>,
}

fn is_name_char(symbol: char) -> bool {
    symbol.is_alphanumeric() || symbol == '_'
}

/// The bytes at the start of `text` whose characters pass `is_part`.
fn run_length(text: &str, is_part: impl Fn(char) -> bool) -> usize {
    text.find(|symbol| !is_part(symbol)).unwrap_or(text.len())
}

/// The length of the block comment `text` starts with; comments nest.
fn block_comment_length(text: &str) -> usize {
    let mut depth = 0_usize;
    let mut cursor = 0;
    while let Some(rest) = text.get(cursor..) {
        let Some(found) = rest.find(['/', '*']) else {
            break;
        };
        cursor += found;
        let rest = text.get(cursor..).unwrap_or_default();
        if rest.starts_with("/*") {
            depth += 1;
            cursor += 2;
            continue;
        }
        if !rest.starts_with("*/") {
            cursor += 1;
            continue;
        }
        depth = depth.saturating_sub(1);
        cursor += 2;
        if depth == 0 {
            return cursor;
        }
    }
    text.len()
}

/// The length of the character literal `text` starts with.
fn character_length(text: &str) -> usize {
    let mut is_escaped = false;
    for (index, symbol) in text.char_indices().skip(1) {
        let is_end = !is_escaped && matches!(symbol, '\'' | '\n');
        if is_end {
            return index + 1;
        }
        is_escaped = !is_escaped && symbol == '\\';
    }
    text.len()
}

/// The length of the number `text` starts with; a dot counts only before a digit.
fn number_length(text: &str) -> usize {
    let whole = run_length(text, is_name_char);
    let after = text.get(whole..).unwrap_or_default();
    let fraction = after.strip_prefix('.').unwrap_or_default();
    if fraction.starts_with(|symbol: char| symbol.is_ascii_digit()) {
        return whole + 1 + run_length(fraction, is_name_char);
    }
    whole
}

/// The kind and length of the comment `text` starts with, if one does.
fn comment(text: &str) -> Option<(Kind, usize)> {
    if text.starts_with("//") {
        let line = text.find('\n').unwrap_or(text.len());
        let body = text.get(..line).unwrap_or_default();
        return Some((Kind::LineComment, body.trim_end_matches('\r').len()));
    }
    if !text.starts_with("/*") {
        return None;
    }
    let length = block_comment_length(text);
    let is_doc = text.starts_with("/**") && length > "/**/".len();
    let kind = if is_doc {
        Kind::Doc
    } else {
        Kind::BlockComment
    };
    Some((kind, length))
}

/// The kind and length of the code leaf `text` starts with (not a string).
fn code_leaf(text: &str) -> (Kind, usize) {
    if let Some(found) = comment(text) {
        return found;
    }
    let first = text.chars().next().unwrap_or_default();
    match first {
        '\'' => (Kind::Literal, character_length(text)),
        '`' => {
            let after = text.get(1..).unwrap_or_default();
            let name = run_length(after, |symbol| !matches!(symbol, '`' | '\n'));
            (Kind::Word, name + 2)
        }
        _ if first.is_whitespace() => (Kind::White, run_length(text, char::is_whitespace)),
        _ if first.is_ascii_digit() => (Kind::Literal, number_length(text)),
        _ if is_name_char(first) => (Kind::Word, run_length(text, is_name_char)),
        _ => {
            let operator = OPERATORS
                .iter()
                .find(|operator| text.starts_with(**operator));
            let length = operator.map_or(first.len_utf8(), |found| found.len());
            (Kind::Punct, length)
        }
    }
}

impl<'a> Lexer<'a> {
    fn rest(&self) -> &'a str {
        self.text.get(self.cursor..).unwrap_or_default()
    }

    /// Adds a leaf of `length` bytes, which ends on a character boundary or at the end of the text.
    fn push(&mut self, kind: Kind, length: usize) {
        let end = self
            .text
            .ceil_char_boundary((self.cursor + length.max(1)).min(self.text.len()));
        self.leaves.push(Leaf {
            kind,
            start: self.cursor,
            end,
            partner: None,
            outer: self.open.last().copied(),
        });
        self.cursor = end;
    }

    fn read_code(&mut self) {
        let rest = self.rest();
        if rest.starts_with('"') {
            let is_raw = rest.starts_with(RAW_QUOTE);
            self.mode = if is_raw { Mode::Raw } else { Mode::Line };
            self.push(Kind::Literal, if is_raw { RAW_QUOTE.len() } else { 1 });
            return;
        }
        match rest.chars().next() {
            Some('(' | '[' | '{') => self.push_open(1),
            Some(')') => self.push_close("("),
            Some(']') => self.push_close("["),
            Some('}') => self.push_close("{"),
            _ => {
                let (kind, length) = code_leaf(rest);
                self.push(kind, length);
            }
        }
    }

    fn push_open(&mut self, length: usize) {
        let index = self.leaves.len();
        self.push(Kind::Punct, length);
        self.open.push(index);
    }

    fn opener_text(&self, index: usize) -> &'a str {
        self.leaves
            .get(index)
            .and_then(|leaf| self.text.get(leaf.start..leaf.end))
            .unwrap_or_default()
    }

    fn push_close(&mut self, opener: &str) {
        let top = self.open.last().copied();
        let found = top.filter(|&index| self.opener_text(index).ends_with(opener));
        if let Some(open) = found {
            self.open.pop();
            let close = self.leaves.len();
            if let Some(leaf) = self.leaves.get_mut(open) {
                leaf.partner = Some(close);
            }
            if self.opener_text(open) == TEMPLATE_OPEN {
                self.mode = self.suspended.pop().unwrap_or(Mode::Code);
            }
        }
        self.push(Kind::Punct, 1);
        if let Some(leaf) = self.leaves.last_mut() {
            leaf.partner = found;
        }
    }

    fn read_string(&mut self) {
        let rest = self.rest();
        if rest.starts_with(TEMPLATE_OPEN) {
            self.suspended.push(self.mode);
            self.mode = Mode::Code;
            self.push_open(TEMPLATE_OPEN.len());
            return;
        }
        if rest.starts_with('\n') {
            if self.mode == Mode::Raw {
                self.push(Kind::Literal, 1);
            } else {
                // a plain string never spans lines: an unclosed one ends here
                self.mode = Mode::Code;
            }
            return;
        }
        let quotes = run_length(rest, |symbol| symbol == '"');
        let closing = match self.mode {
            Mode::Raw => RAW_QUOTE.len(),
            Mode::Code | Mode::Line => 1,
        };
        if quotes >= closing {
            let length = if self.mode == Mode::Raw { quotes } else { 1 };
            self.mode = Mode::Code;
            self.push(Kind::Literal, length);
            return;
        }
        let length = quotes + piece_length(rest.get(quotes..).unwrap_or_default(), self.mode);
        self.push(Kind::Literal, length);
    }
}

/// The bytes of plain text at the start of `text`, up to a quote, a template or the end of the line.
fn piece_length(text: &str, mode: Mode) -> usize {
    let mut is_escaped = false;
    for (index, symbol) in text.char_indices() {
        let is_template = symbol == '$'
            && text
                .get(index..)
                .is_some_and(|tail| tail.starts_with(TEMPLATE_OPEN));
        let is_end = symbol == '\n' || (!is_escaped && (symbol == '"' || is_template));
        if is_end {
            return index;
        }
        is_escaped = !is_escaped && mode == Mode::Line && symbol == '\\';
    }
    text.len()
}
