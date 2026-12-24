//! Splits Kotlin text into tokens the way Kotlin's own lexer does, with white space and comments apart.

use super::kind::{Kind, OPERATORS, word_kind};

/// The quotes around a string literal that may span lines.
const RAW_QUOTES: &str = "\"\"\"";

/// A piece of the text.
#[derive(Clone, Copy, Debug)]
pub(super) struct Token {
    pub(super) kind: Kind,
    pub(super) start: usize,
    pub(super) end: usize,
    /// How many trivia tokens of the file come before this one.
    pub(super) trivia_end: usize,
    /// Whether a line break stands between the token before and this one.
    pub(super) is_after_newline: bool,
}

/// The tokens of a file.
#[derive(Default)]
pub(super) struct Lexed {
    /// Everything but trivia, closed by an `Eof`.
    pub(super) tokens: Vec<Token>,
    /// White space and comments.
    pub(super) trivia: Vec<Token>,
    /// Whether some character fits no token.
    pub(super) has_failed: bool,
}

#[derive(Clone, Copy)]
enum Mode {
    /// Code, with how many braces are open in it.
    Code { depth: usize },
    /// The inside of a string; `dollars` start a template in it.
    Text { is_raw: bool, dollars: usize },
}

pub(super) fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
}

fn is_word_start(byte: u8) -> bool {
    is_word_byte(byte) && !byte.is_ascii_digit()
}

fn is_name_start(byte: u8) -> bool {
    is_word_start(byte) || byte == b'`'
}

struct Lexer<'s> {
    text: &'s str,
    offset: usize,
    modes: Vec<Mode>,
    is_after_newline: bool,
    out: Lexed,
}

/// The tokens of `text`.
pub(super) fn lex(text: &str) -> Lexed {
    let mut lexer = Lexer {
        text,
        offset: 0,
        modes: vec![Mode::Code { depth: 0 }],
        is_after_newline: false,
        out: Lexed::default(),
    };
    while lexer.offset < text.len() && !lexer.out.has_failed {
        match lexer.modes.last().copied() {
            Some(Mode::Text { is_raw, dollars }) => lexer.text_token(is_raw, dollars),
            Some(Mode::Code { .. }) | None => lexer.code_token(),
        }
    }
    if lexer.modes.len() != 1 {
        lexer.out.has_failed = true;
    }
    lexer.push(Kind::Eof, 0);
    lexer.out
}

impl Lexer<'_> {
    fn rest(&self) -> &str {
        self.text.get(self.offset..).unwrap_or_default()
    }

    fn byte(&self, ahead: usize) -> u8 {
        self.text
            .as_bytes()
            .get(self.offset + ahead)
            .copied()
            .unwrap_or_default()
    }

    /// How many bytes from `from` on satisfy `is_part`.
    fn run(&self, from: usize, is_part: impl Fn(u8) -> bool) -> usize {
        self.rest()
            .bytes()
            .skip(from)
            .take_while(|byte| is_part(*byte))
            .count()
    }

    fn push(&mut self, kind: Kind, length: usize) {
        self.out.tokens.push(Token {
            kind,
            start: self.offset,
            end: self.offset + length,
            trivia_end: self.out.trivia.len(),
            is_after_newline: self.is_after_newline,
        });
        self.is_after_newline = false;
        self.offset += length;
    }

    fn push_trivia(&mut self, kind: Kind, length: usize) {
        let piece = self.rest().get(..length).unwrap_or_default();
        self.is_after_newline |= kind == Kind::Whitespace && piece.contains('\n');
        self.out.trivia.push(Token {
            kind,
            start: self.offset,
            end: self.offset + length,
            trivia_end: 0,
            is_after_newline: false,
        });
        self.offset += length;
    }

    fn code_token(&mut self) {
        let byte = self.byte(0);
        let next = self.byte(1);
        match byte {
            b' ' | b'\t' | b'\n' | b'\r' | b'\x0c' => {
                let length = self.run(0, |part| part.is_ascii_whitespace());
                self.push_trivia(Kind::Whitespace, length);
            }
            b'/' if matches!(next, b'/' | b'*') => self.comment(next == b'*'),
            b'#' if self.offset == 0 && next == b'!' => self.comment(false),
            b'`' => {
                let length = self.run(1, |part| part != b'`' && part != b'\n') + 2;
                self.push(Kind::Identifier, length);
            }
            b'"' => self.open_string(0),
            b'\'' => self.character(),
            // Kotlin reads this as one token, which fits nowhere
            b';' if next == b';' => self.out.has_failed = true,
            b'$' => {
                let dollars = self.run(0, |part| part == b'$');
                if self.byte(dollars) == b'"' {
                    self.push(Kind::InterpolationPrefix, dollars);
                    self.open_string(dollars);
                } else {
                    self.out.has_failed = true;
                }
            }
            b'0'..=b'9' => self.number(),
            b'.' if next.is_ascii_digit() => self.number(),
            // `Type?::member`, where `?:` is no operator
            b'?' if self.rest().starts_with("?::") => self.push(Kind::Quest, 1),
            _ if is_word_start(byte) => self.word(),
            _ => self.operator(),
        }
    }

    fn comment(&mut self, is_block: bool) {
        if !is_block {
            let line = self.rest().lines().next().unwrap_or_default();
            let length = line.len();
            self.push_trivia(Kind::EolComment, length);
            return;
        }
        let bytes = self.rest().as_bytes();
        let mut depth = 0_usize;
        let mut length = 0;
        while let Some(pair) = bytes.get(length..length + 2) {
            match pair {
                b"/*" => depth += 1,
                b"*/" => depth -= 1,
                _ => {
                    length += 1;
                    continue;
                }
            }
            length += 2;
            if depth == 0 {
                break;
            }
        }
        if depth > 0 {
            self.out.has_failed = true;
            return;
        }
        let is_doc = self.rest().starts_with("/**") && length > "/**/".len();
        let kind = if is_doc {
            Kind::DocComment
        } else {
            Kind::BlockComment
        };
        self.push_trivia(kind, length);
    }

    fn open_string(&mut self, dollars: usize) {
        let is_raw = self.rest().starts_with(RAW_QUOTES);
        self.push(Kind::OpenQuote, if is_raw { RAW_QUOTES.len() } else { 1 });
        let dollars = dollars.max(1);
        self.modes.push(Mode::Text { is_raw, dollars });
    }

    fn character(&mut self) {
        let mut length = 1;
        loop {
            match self.byte(length) {
                b'\'' => break,
                b'\\' => length += 2,
                // Kotlin reads an unclosed one up to the end of the line
                b'\r' | b'\n' | 0 => {
                    self.push(Kind::Literal, length);
                    return;
                }
                _ => length += 1,
            }
        }
        self.push(Kind::Literal, length + 1);
    }

    fn number(&mut self) {
        let is_prefixed = self.byte(0) == b'0' && matches!(self.byte(1), b'x' | b'X' | b'b' | b'B');
        let is_digit = |part: u8| part.is_ascii_digit() || part == b'_';
        if is_prefixed {
            let length = self.run(0, is_word_byte);
            self.push(Kind::Literal, length);
            return;
        }
        let mut length = self.run(0, is_digit);
        if self.byte(length) == b'.' && self.byte(length + 1).is_ascii_digit() {
            length += 1;
            length += self.run(length, is_digit);
        }
        if matches!(self.byte(length), b'e' | b'E') {
            // Kotlin takes the `e` even when no digits follow
            let sign = usize::from(matches!(self.byte(length + 1), b'+' | b'-'));
            length += 1 + sign;
            length += self.run(length, is_digit);
        }
        length += self.run(length, |part| {
            matches!(part, b'f' | b'F' | b'u' | b'U' | b'L')
        });
        self.push(Kind::Literal, length);
    }

    fn word(&mut self) {
        let length = self.run(0, is_word_byte);
        let kind = word_kind(self.rest().get(..length).unwrap_or_default());
        if kind == Kind::AsKeyword && self.byte(length) == b'?' {
            self.push(Kind::AsSafe, length + 1);
            return;
        }
        self.push(kind, length);
    }

    fn operator(&mut self) {
        let negated = [("!in", Kind::NotIn), ("!is", Kind::NotIs)]
            .into_iter()
            .find(|(text, _)| {
                self.rest().starts_with(text) && !is_word_byte(self.byte(text.len()))
            });
        let found = negated.or_else(|| {
            OPERATORS
                .into_iter()
                .find(|(text, _)| self.rest().starts_with(text))
        });
        let Some((text, kind)) = found else {
            self.out.has_failed = true;
            return;
        };
        let kind = self.count_brace(kind);
        self.push(kind, text.len());
    }

    /// Keeps the count of open braces; the one that closes `${` ends the code inside a string.
    fn count_brace(&mut self, kind: Kind) -> Kind {
        let is_nested = self.modes.len() > 1;
        let Some(Mode::Code { depth }) = self.modes.last_mut() else {
            return kind;
        };
        match kind {
            Kind::LBrace => *depth += 1,
            Kind::RBrace if *depth == 0 && is_nested => {
                self.modes.pop();
                return Kind::LongEntryEnd;
            }
            Kind::RBrace => *depth = depth.saturating_sub(1),
            _ => {}
        }
        kind
    }

    fn text_token(&mut self, is_raw: bool, dollars: usize) {
        match self.byte(0) {
            b'"' => self.quote(is_raw),
            b'\r' if is_raw && self.byte(1) == b'\n' => self.push(Kind::RegularStringPart, 2),
            b'\n' | b'\\' if is_raw => self.push(Kind::RegularStringPart, 1),
            b'\n' => self.out.has_failed = true,
            b'\\' => {
                let length = if self.byte(1) == b'u' { 6 } else { 2 };
                self.push(Kind::EscapeSequence, length);
            }
            b'$' => self.template_entry(dollars),
            _ => {
                let length = self.run(1, |part| {
                    !matches!(part, b'"' | b'\r' | b'\n' | b'\\' | b'$')
                });
                let length = length + 1;
                self.push(Kind::RegularStringPart, length);
            }
        }
    }

    fn quote(&mut self, is_raw: bool) {
        let count = self.run(0, |part| part == b'"');
        if is_raw && count < RAW_QUOTES.len() {
            self.push(Kind::RegularStringPart, 1);
            return;
        }
        let closing = if is_raw { RAW_QUOTES.len() } else { 1 };
        if is_raw && count > closing {
            self.push(Kind::RegularStringPart, count - closing);
        }
        self.push(Kind::ClosingQuote, closing);
        self.modes.pop();
    }

    fn template_entry(&mut self, dollars: usize) {
        let count = self.run(0, |part| part == b'$');
        let next = self.byte(count);
        let is_long = next == b'{';
        let is_entry = count >= dollars && (is_long || is_name_start(next));
        if !is_entry {
            self.push(Kind::RegularStringPart, 1);
            return;
        }
        if count > dollars {
            self.push(Kind::RegularStringPart, count - dollars);
        }
        if is_long {
            self.push(Kind::LongEntryStart, dollars + 1);
            self.modes.push(Mode::Code { depth: 0 });
            return;
        }
        self.push(Kind::ShortEntryStart, dollars);
        if next == b'`' {
            let length = self.run(1, |part| part != b'`' && part != b'\n') + 2;
            self.push(Kind::Identifier, length);
            return;
        }
        self.word();
    }
}
