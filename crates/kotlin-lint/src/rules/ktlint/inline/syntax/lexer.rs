//! Splits a Kotlin file into tokens the way the Kotlin compiler's lexer does.

use super::token::{HARD_KEYWORDS, Kind, LONG_SYMBOLS, Token};

/// Hard keywords a label may follow without a space.
const LABELLED: [&str; 5] = ["break", "continue", "return", "super", "this"];

/// What the lexer is inside of.
pub(super) enum Scope {
    /// A string that ends at this quote and whose templates start with so many `$`.
    String { quote: &'static str, dollars: usize },
    /// The code of a `${`, with the number of braces open in it.
    Template(usize),
}

/// Reads a text from its start, token by token.
pub(super) struct Lexer<'text> {
    text: &'text str,
    position: usize,
    /// What is open here, the innermost last.
    pub(super) scopes: Vec<Scope>,
    tokens: Vec<Token>,
}

/// The tokens of `text`, between two empty edges.
pub(super) fn tokenize(text: &str) -> Vec<Token> {
    let mut lexer = Lexer {
        text,
        position: 0,
        scopes: Vec::new(),
        tokens: Vec::with_capacity(text.len() / 3),
    };
    lexer.push(Kind::Edge, 0);
    while lexer.position < text.len() {
        match lexer.scopes.last() {
            Some(&Scope::String { quote, dollars }) => lexer.string_part(quote, dollars),
            _ => lexer.code_token(),
        }
    }
    lexer.push(Kind::Edge, 0);
    lexer.tokens
}

/// Whether a name may hold `symbol`.
pub(super) fn is_word_character(symbol: char) -> bool {
    symbol.is_alphanumeric() || symbol == '_'
}

/// How far `text` holds nothing but what `is_part` accepts, in bytes.
pub(super) fn length_while(text: &str, is_part: impl Fn(char) -> bool) -> usize {
    text.find(|symbol| !is_part(symbol)).unwrap_or(text.len())
}

impl<'text> Lexer<'text> {
    /// The text not read yet.
    pub(super) fn rest(&self) -> &'text str {
        self.text.get(self.position..).unwrap_or_default()
    }

    /// Adds a token of the next `length` bytes.
    pub(super) fn push(&mut self, kind: Kind, length: usize) {
        let start = self.position;
        self.position += length;
        self.tokens.push(Token {
            kind,
            start,
            end: self.position,
            is_in_string: !self.scopes.is_empty(),
        });
    }

    fn code_token(&mut self) {
        let rest = self.rest();
        let Some(first) = rest.chars().next() else {
            return;
        };
        if first.is_whitespace() {
            self.push(Kind::Space, length_while(rest, char::is_whitespace));
            return;
        }
        if self.open_quote() {
            return;
        }
        if let Some((kind, length)) = comment(rest, self.position == 0) {
            self.push(kind, length);
            return;
        }
        if first.is_ascii_digit() || is_leading_dot_number(rest) {
            self.push(Kind::Literal, number_length(rest));
            return;
        }
        match first {
            '\'' => self.push(Kind::Literal, character_length(rest)),
            '`' => {
                let name = rest.get(1..).unwrap_or_default();
                self.push(Kind::Word, name.find('`').map_or(rest.len(), |end| end + 2));
            }
            '@' if self.is_after_labelled_keyword() => {
                let name = rest.get(1..).unwrap_or_default();
                self.push(
                    Kind::LabelReference,
                    1 + length_while(name, is_word_character),
                );
            }
            _ => self.symbol_or_word(rest, first),
        }
    }

    fn symbol_or_word(&mut self, rest: &str, first: char) {
        let long = LONG_SYMBOLS
            .iter()
            .find(|symbol| rest.starts_with(**symbol) && is_whole(rest, symbol));
        if let Some(symbol) = long {
            self.push(Kind::Symbol, symbol.len());
            return;
        }
        if is_word_character(first) {
            let length = length_while(rest, is_word_character);
            let is_hard = rest
                .get(..length)
                .is_some_and(|word| HARD_KEYWORDS.contains(&word));
            self.push(if is_hard { Kind::Keyword } else { Kind::Word }, length);
            return;
        }
        let depth_change = match self.scopes.last_mut() {
            Some(Scope::Template(depth)) => {
                match first {
                    '{' => *depth += 1,
                    '}' => *depth = depth.saturating_sub(1),
                    _ => {}
                }
                *depth
            }
            _ => 1,
        };
        if depth_change == 0 && first == '}' {
            self.push(Kind::TemplateEnd, 1);
            self.scopes.pop();
            return;
        }
        self.push(Kind::Symbol, first.len_utf8());
    }

    fn is_after_labelled_keyword(&self) -> bool {
        self.tokens.last().is_some_and(|token| {
            let word = self.text.get(token.start..token.end).unwrap_or_default();
            token.kind == Kind::Keyword && LABELLED.contains(&word)
        })
    }
}

/// Whether `symbol` ends where a word would not go on (`!is` in `!isEmpty` does not).
fn is_whole(rest: &str, symbol: &str) -> bool {
    let ends_in_word = symbol.ends_with(is_word_character);
    let goes_on = rest
        .get(symbol.len()..)
        .is_some_and(|after| after.starts_with(is_word_character));
    !(ends_in_word && goes_on)
}

fn comment(rest: &str, is_file_start: bool) -> Option<(Kind, usize)> {
    let line_length = length_while(rest, |symbol| !matches!(symbol, '\n' | '\r'));
    let is_line = rest.starts_with("//") || (is_file_start && rest.starts_with("#!"));
    if is_line {
        return Some((Kind::LineComment, line_length));
    }
    if !rest.starts_with("/*") {
        return None;
    }
    let is_doc = rest.starts_with("/**") && !rest.starts_with("/**/");
    let kind = if is_doc {
        Kind::DocComment
    } else {
        Kind::BlockComment
    };
    Some((kind, block_comment_length(rest)))
}

/// Block comments nest in Kotlin.
fn block_comment_length(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut depth = 0_usize;
    let mut i = 0;
    while let Some(pair) = bytes.get(i..i + 2) {
        match pair {
            b"/*" => depth += 1,
            b"*/" => depth -= 1,
            _ => {
                i += 1;
                continue;
            }
        }
        i += 2;
        if depth == 0 {
            return i;
        }
    }
    rest.len()
}

fn is_leading_dot_number(rest: &str) -> bool {
    rest.strip_prefix('.')
        .is_some_and(|after| after.starts_with(|symbol: char| symbol.is_ascii_digit()))
}

fn number_length(rest: &str) -> usize {
    let mut length = length_while(rest, is_word_character);
    let after = rest.get(length..).unwrap_or_default();
    if is_leading_dot_number(after) {
        length += 1 + length_while(after.get(1..).unwrap_or_default(), is_word_character);
    }
    let digits = rest.get(..length).unwrap_or_default();
    let after = rest.get(length..).unwrap_or_default();
    let is_exponent = digits.ends_with(['e', 'E']) && !digits.starts_with("0x");
    if is_exponent && after.starts_with(['+', '-']) {
        length += 1 + length_while(after.get(1..).unwrap_or_default(), is_word_character);
    }
    length
}

fn character_length(rest: &str) -> usize {
    let mut is_escaped = false;
    for (index, symbol) in rest.char_indices().skip(1) {
        match symbol {
            '\n' => return index,
            '\'' if !is_escaped => return index + 1,
            _ => is_escaped = symbol == '\\' && !is_escaped,
        }
    }
    rest.len()
}
