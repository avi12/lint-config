//! Cuts Kotlin text into tokens as the compiler's lexer does: no byte is left out, and a raw string gives one token a
//! line and one a line break.

use std::cmp::Ordering;

use super::kind::Kind;
use super::token_text::{punctuation, word_kind};

const RAW_QUOTE: &str = "\"\"\"";
const NEGATED: usize = "!in".len();

/// A piece of the text, by bytes.
#[derive(Clone, Copy, Debug)]
pub(super) struct Token {
    pub(super) kind: Kind,
    pub(super) start: usize,
    pub(super) end: usize,
}

/// What the lexer is inside of.
#[derive(Clone, Copy)]
enum Mode {
    /// `${ }`, with the braces opened in it so far.
    Entry { braces: usize },
    /// A string, with the number of `$` an entry of it needs.
    Text { is_raw: bool, dollars: usize },
}

struct Lexer<'src> {
    text: &'src str,
    position: usize,
    modes: Vec<Mode>,
    tokens: Vec<Token>,
}

/// The tokens of `text`, white space and comments included.
pub(super) fn tokens(text: &str) -> Vec<Token> {
    const BYTES_PER_TOKEN: usize = 4;
    let mut lexer = Lexer {
        text,
        position: 0,
        modes: Vec::new(),
        tokens: Vec::with_capacity(text.len() / BYTES_PER_TOKEN),
    };
    while lexer.position < text.len() {
        match lexer.modes.last().copied() {
            Some(Mode::Text { is_raw, dollars }) => lexer.string_token(is_raw, dollars),
            _ => lexer.code_token(),
        }
    }
    lexer.tokens
}

/// Whether `symbol` may stand inside a name.
fn is_word(symbol: char) -> bool {
    symbol.is_alphanumeric() || symbol == '_'
}

fn is_space(symbol: char) -> bool {
    matches!(symbol, ' ' | '\n' | '\t' | '\r' | '\u{c}')
}

/// The bytes at the start of `text` whose characters pass `is_part`.
fn run(text: &str, is_part: impl Fn(char) -> bool) -> usize {
    text.find(|symbol| !is_part(symbol)).unwrap_or(text.len())
}

/// The bytes of the line break `text` starts with.
fn line_break(text: &str) -> usize {
    ["\n", "\r\n"]
        .iter()
        .find(|end| text.starts_with(**end))
        .map_or(0, |end| end.len())
}

fn line_length(rest: &str) -> usize {
    rest.lines().next().unwrap_or_default().len()
}

fn number_length(text: &str) -> usize {
    let is_hex = text.starts_with("0x") || text.starts_with("0X");
    let mut length = run(text, is_word);
    let digits = text.get(length..).and_then(|rest| rest.strip_prefix('.'));
    if let Some(digits) =
        digits.filter(|rest| rest.starts_with(|digit: char| digit.is_ascii_digit()))
    {
        length += 1 + run(digits, is_word);
    }
    let has_exponent = !is_hex
        && text
            .get(..length)
            .is_some_and(|number| number.ends_with(['e', 'E']));
    let power = text
        .get(length..)
        .and_then(|rest| rest.strip_prefix(['+', '-']));
    match power {
        Some(power) if has_exponent => length + 1 + run(power, is_word),
        _ => length,
    }
}

/// The bytes of the `'…'` at the start of `text`.
fn character_length(text: &str) -> usize {
    let mut is_escaped = false;
    for (index, symbol) in text.char_indices().skip(1) {
        match symbol {
            '\n' => return index,
            '\'' if !is_escaped => return index + 1,
            _ => is_escaped = symbol == '\\' && !is_escaped,
        }
    }
    text.len()
}

/// The bytes of the block comment at the start of `text`; one may hold others.
fn comment_length(text: &str) -> usize {
    let mut depth = 0_usize;
    let mut position = 0;
    while let Some(found) = text.get(position..).and_then(|rest| rest.find(['*', '/'])) {
        position += found;
        let rest = text.get(position..).unwrap_or_default();
        if rest.starts_with("/*") {
            depth += 1;
            position += 2;
        } else if rest.starts_with("*/") {
            depth = depth.saturating_sub(1);
            position += 2;
            if depth == 0 {
                return position;
            }
        } else {
            position += 1;
        }
    }
    text.len()
}

/// `!in` or `!is`, unless the word goes on (`!isEmpty`).
fn negated_word(rest: &str) -> Option<Kind> {
    let kind = match rest.get(..NEGATED)? {
        "!in" => Kind::NotIn,
        "!is" => Kind::NotIs,
        _ => return None,
    };
    let is_longer = rest.chars().nth(NEGATED).is_some_and(is_word);
    (!is_longer).then_some(kind)
}

impl<'src> Lexer<'src> {
    fn rest(&self) -> &'src str {
        self.text.get(self.position..).unwrap_or_default()
    }

    fn push(&mut self, kind: Kind, length: usize) {
        let start = self.position;
        // A token is never empty, so the loop over the text always ends
        let step = self.rest().chars().next().map_or(1, char::len_utf8);
        self.position = start + length.max(step);
        self.tokens.push(Token {
            kind,
            start,
            end: self.position,
        });
    }

    fn code_token(&mut self) {
        let rest = self.rest();
        let Some(first) = rest.chars().next() else {
            return;
        };
        match first {
            _ if is_space(first) => self.push(Kind::Space, run(rest, is_space)),
            '0'..='9' => self.push(Kind::Number, number_length(rest)),
            '\'' => self.push(Kind::Character, character_length(rest)),
            '"' => self.open_string(0),
            '`' => {
                let name = rest.get(1..).unwrap_or_default();
                self.push(Kind::Name, name.find(['`', '\n']).map_or(1, |end| end + 2));
            }
            '$' => self.dollar(rest),
            '{' | '}' => self.brace(first == '{'),
            '/' if rest.starts_with("//") => self.push(Kind::LineComment, line_length(rest)),
            '/' if rest.starts_with("/*") => self.block_comment(rest),
            '#' if self.position == 0 && rest.starts_with("#!") => {
                self.push(Kind::LineComment, line_length(rest));
            }
            _ if is_word(first) => self.word(rest),
            _ => self.symbol(rest),
        }
    }

    fn word(&mut self, rest: &str) {
        let length = run(rest, is_word);
        if rest.starts_with("as?") {
            self.push(Kind::AsSafe, length + 1);
            return;
        }
        self.push(word_kind(rest.get(..length).unwrap_or_default()), length);
    }

    fn block_comment(&mut self, rest: &str) {
        let is_doc = rest.starts_with("/**") && !rest.starts_with("/**/");
        let kind = if is_doc {
            Kind::DocComment
        } else {
            Kind::BlockComment
        };
        self.push(kind, comment_length(rest));
    }

    fn symbol(&mut self, rest: &str) {
        if let Some(kind) = negated_word(rest) {
            self.push(kind, NEGATED);
            return;
        }
        let is_fraction = rest.starts_with('.')
            && rest
                .chars()
                .nth(1)
                .is_some_and(|next| next.is_ascii_digit());
        if is_fraction {
            self.push(Kind::Number, number_length(rest));
            return;
        }
        let (kind, length) = punctuation(rest).unwrap_or((Kind::Unknown, 1));
        self.push(kind, length);
    }

    /// The `$$` before a string whose entries need as many; nothing else in code starts with one.
    fn dollar(&mut self, rest: &str) {
        let dollars = run(rest, |symbol| symbol == '$');
        let is_prefix = rest
            .get(dollars..)
            .is_some_and(|next| next.starts_with('"'));
        if is_prefix {
            self.push(Kind::QuotePrefix, dollars);
            self.open_string(dollars);
            return;
        }
        self.push(Kind::Unknown, dollars);
    }

    fn open_string(&mut self, dollars: usize) {
        let is_raw = self.rest().starts_with(RAW_QUOTE);
        self.push(Kind::OpenQuote, if is_raw { RAW_QUOTE.len() } else { 1 });
        self.modes.push(Mode::Text {
            is_raw,
            dollars: dollars.max(1),
        });
    }

    fn brace(&mut self, is_open: bool) {
        let kind = if is_open {
            Kind::LeftBrace
        } else {
            Kind::RightBrace
        };
        let Some(Mode::Entry { braces }) = self.modes.last_mut() else {
            self.push(kind, 1);
            return;
        };
        if is_open {
            *braces += 1;
        } else if let Some(open) = braces.checked_sub(1) {
            *braces = open;
        } else {
            self.modes.pop();
            self.push(Kind::LongEntryEnd, 1);
            return;
        }
        self.push(kind, 1);
    }

    fn string_token(&mut self, is_raw: bool, dollars: usize) {
        let rest = self.rest();
        let break_length = line_break(rest);
        let Some(first) = rest.chars().next() else {
            return;
        };
        match first {
            '"' => self.string_quote(rest, is_raw),
            '$' => self.string_dollar(rest, dollars),
            '\\' if is_raw => self.push(Kind::StringPart, 1),
            '\\' => {
                let escaped = rest.chars().nth(1).map_or(0, char::len_utf8);
                self.push(Kind::Escape, 1 + escaped);
            }
            _ if break_length > 0 && is_raw => self.push(Kind::StringPart, break_length),
            _ if break_length > 0 => {
                // A plain string that is not closed: an error to the parser
                self.modes.pop();
                self.push(Kind::Unknown, break_length);
            }
            _ => {
                let end = rest.find(['\\', '"', '\n', '$']).unwrap_or(rest.len());
                let part = rest.get(..end).unwrap_or_default();
                let is_before_break = rest.get(end..).is_some_and(|next| next.starts_with('\n'));
                let body = part.strip_suffix('\r').filter(|_| is_before_break);
                self.push(Kind::StringPart, body.unwrap_or(part).len());
            }
        }
    }

    fn string_quote(&mut self, rest: &str, is_raw: bool) {
        if !is_raw {
            self.modes.pop();
            self.push(Kind::CloseQuote, 1);
            return;
        }
        let quotes = run(rest, |symbol| symbol == '"');
        match quotes.cmp(&RAW_QUOTE.len()) {
            Ordering::Less => self.push(Kind::StringPart, 1),
            Ordering::Equal => {
                self.modes.pop();
                self.push(Kind::CloseQuote, quotes);
            }
            Ordering::Greater => self.push(Kind::StringPart, quotes - RAW_QUOTE.len()),
        }
    }

    fn string_dollar(&mut self, rest: &str, needed: usize) {
        let dollars = run(rest, |symbol| symbol == '$');
        let next = rest.get(dollars..).unwrap_or_default();
        let is_long = next.starts_with('{');
        let is_short =
            next.starts_with(|symbol: char| matches!(symbol, '_' | '`') || symbol.is_alphabetic());
        let is_entry = (is_long || is_short) && dollars >= needed;
        if !is_entry {
            self.push(Kind::StringPart, dollars);
            return;
        }
        if dollars > needed {
            self.push(Kind::StringPart, dollars - needed);
        }
        if is_long {
            self.push(Kind::LongEntryStart, needed + 1);
            self.modes.push(Mode::Entry { braces: 0 });
            return;
        }
        self.push(Kind::ShortEntryStart, needed);
        self.code_token();
    }
}
