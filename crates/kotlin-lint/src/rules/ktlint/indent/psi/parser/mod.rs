//! The parser: a cursor over the tokens that matter and a stack of what is parsed and has no parent yet.
//!
//! An element is closed by taking everything above its [`Mark`] off that stack, so closing twice at one mark wraps
//! what was closed before, and undoing an attempt is cutting the stack back. After an error the cursor reads as the
//! end of the file: every loop ends, and unless the attempt is undone the file has no tree.

mod atoms;
mod blocks;
mod classes;
mod control;
mod expressions;
mod functions;
mod modifiers;
mod types;

use super::kind::Kind;
use super::lexer::Token;

/// How deep expressions and types may nest; no real file comes near, and it keeps the recursion off the stack's end.
const DEPTH_LIMIT: usize = 150;

/// Which white space and comments beside an element belong to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Binding {
    /// None.
    Bare,
    /// A `KDoc` before it and comments that end its line.
    Documented,
    /// As `Documented`, and the plain comments on the lines right before it.
    Commented,
    /// All comments up to its neighbours: the body of a lambda.
    Filled,
    /// None, and it stands right after the token before it although nothing is in it.
    Tied,
}

/// What the parser made.
#[derive(Debug)]
pub(super) enum Item {
    /// A token, by its index among all tokens, and the number of them it joins.
    Token {
        kind: Kind,
        raw: usize,
        count: usize,
    },
    /// An element and its parts, in order.
    Element(Element),
}

/// An element with its parts.
#[derive(Debug)]
pub(super) struct Element {
    pub(super) kind: Kind,
    pub(super) binding: Binding,
    pub(super) parts: Vec<Item>,
}

/// A place in the text to close an element at, or to go back to.
#[derive(Clone, Copy)]
struct Mark {
    parts: usize,
    position: usize,
    has_failed: bool,
}

/// What reads differently from place to place, put back when the place ends.
#[derive(Clone, Copy)]
struct Reading {
    /// Whether a line break ends an expression here; not inside parentheses.
    has_line_breaks: bool,
    /// How many brackets are open since the `by` of a super type, where a lambda is the class body instead.
    brackets_in_delegate: Option<usize>,
    /// Whether `?.`, `?:` and `!!` count as one token here.
    is_joining: bool,
}

struct Parser<'src> {
    text: &'src str,
    tokens: &'src [Token],
    /// The indices of the tokens that are not white space or comments.
    solid: Vec<usize>,
    position: usize,
    /// Where the text ends for now: the type before `.name` is parsed up to that dot.
    limit: usize,
    parts: Vec<Item>,
    has_failed: bool,
    depth: usize,
    reading: Reading,
}

/// The file `tokens` make up, or `None` when they are not valid Kotlin.
pub(super) fn parse(text: &str, tokens: &[Token], is_script: bool) -> Option<Element> {
    let solid: Vec<usize> = tokens
        .iter()
        .enumerate()
        .filter(|(_, token)| !token.kind.is_trivia())
        .map(|(index, _)| index)
        .collect();
    let mut parser = Parser {
        text,
        tokens,
        limit: solid.len(),
        solid,
        position: 0,
        parts: Vec::new(),
        has_failed: false,
        depth: 0,
        reading: Reading {
            has_line_breaks: true,
            brackets_in_delegate: None,
            is_joining: true,
        },
    };
    parser.file(is_script);
    let is_whole = !parser.has_failed && parser.position == parser.solid.len();
    is_whole.then_some(Element {
        kind: Kind::File,
        binding: Binding::Bare,
        parts: parser.parts,
    })
}

impl Parser<'_> {
    fn solid_token(&self, index: usize) -> Option<Token> {
        if index >= self.limit {
            return None;
        }
        self.tokens.get(*self.solid.get(index)?).copied()
    }

    /// The kind at `index` when it and the token that touches it are read as one.
    fn joined(&self, index: usize) -> Option<Kind> {
        let first = self.solid_token(index)?;
        let can_join = self.reading.is_joining && matches!(first.kind, Kind::Quest | Kind::Excl);
        if !can_join {
            return None;
        }
        let second = self.solid_token(index + 1)?;
        if first.end != second.start {
            return None;
        }
        match (first.kind, second.kind) {
            (Kind::Quest, Kind::Dot) => Some(Kind::SafeDot),
            (Kind::Quest, Kind::Colon) => Some(Kind::Elvis),
            (Kind::Excl, Kind::Excl) => Some(Kind::ExclExcl),
            _ => None,
        }
    }

    fn kind_at(&self, index: usize) -> Kind {
        self.joined(index)
            .or_else(|| self.solid_token(index).map(|token| token.kind))
            .unwrap_or(Kind::End)
    }

    /// The kind of the current token.
    fn kind(&self) -> Kind {
        if self.has_failed {
            return Kind::End;
        }
        self.kind_at(self.position)
    }

    /// The kind `steps` tokens after the current one.
    fn ahead(&self, steps: usize) -> Kind {
        let extra = usize::from(steps > 0 && self.joined(self.position).is_some());
        self.kind_at(self.position + steps + extra)
    }

    fn text_at(&self, index: usize) -> &str {
        self.solid_token(index)
            .and_then(|token| self.text.get(token.start..token.end))
            .unwrap_or_default()
    }

    fn is_end(&self) -> bool {
        self.kind() == Kind::End
    }

    fn is_at(&self, kind: Kind) -> bool {
        self.kind() == kind
    }

    /// Whether the current token is the name `word`, a keyword in some places only.
    fn at_word(&self, word: &str) -> bool {
        self.is_at(Kind::Name) && self.text_at(self.position) == word
    }

    /// Whether the token at `index` touches the one before it.
    fn is_touching(&self, index: usize) -> bool {
        let before = index
            .checked_sub(1)
            .and_then(|before| self.solid_token(before));
        match (before, self.solid_token(index)) {
            (Some(before), Some(token)) => before.end == token.start,
            _ => false,
        }
    }

    /// Whether the current token is the first of its line, where that matters.
    fn is_after_break(&self) -> bool {
        self.reading.has_line_breaks && (self.is_end() || self.has_break_before())
    }

    fn has_break_before(&self) -> bool {
        let Some(raw) = self.solid.get(self.position) else {
            return true;
        };
        self.tokens
            .get(..*raw)
            .unwrap_or_default()
            .iter()
            .rev()
            .take_while(|token| token.kind.is_trivia())
            .filter(|token| token.kind == Kind::Space)
            .filter_map(|token| self.text.get(token.start..token.end))
            .any(|space| space.contains('\n'))
    }

    fn is_statement_end(&self) -> bool {
        self.is_end() || self.is_at(Kind::Semicolon) || self.is_after_break()
    }

    fn advance_as(&mut self, kind: Kind) {
        let count = 1 + usize::from(self.joined(self.position).is_some());
        if let Some(raw) = self.solid.get(self.position).copied() {
            self.parts.push(Item::Token { kind, raw, count });
        }
        self.position += count;
    }

    fn advance(&mut self) {
        match self.kind() {
            Kind::End => self.fail(),
            kind => self.advance_as(kind),
        }
    }

    fn eat(&mut self, kind: Kind) -> bool {
        let is_here = self.is_at(kind);
        if is_here {
            self.advance();
        }
        is_here
    }

    fn expect(&mut self, kind: Kind) {
        if !self.eat(kind) {
            self.fail();
        }
    }

    fn fail(&mut self) {
        self.has_failed = true;
    }

    fn mark(&self) -> Mark {
        Mark {
            parts: self.parts.len(),
            position: self.position,
            has_failed: self.has_failed,
        }
    }

    fn undo(&mut self, mark: Mark) {
        self.parts.truncate(mark.parts);
        self.position = mark.position;
        self.has_failed = mark.has_failed;
    }

    /// Whether anything was parsed since `mark`.
    fn has_moved(&self, mark: Mark) -> bool {
        self.position > mark.position
    }

    /// Makes one element of everything parsed since `mark`.
    fn close(&mut self, mark: Mark, kind: Kind) {
        self.close_bound(mark, kind, Binding::Bare);
    }

    fn close_bound(&mut self, mark: Mark, kind: Kind, binding: Binding) {
        let start = mark.parts.min(self.parts.len());
        let parts = self.parts.split_off(start);
        self.parts.push(Item::Element(Element {
            kind,
            binding,
            parts,
        }));
    }

    /// Runs `parse` with line breaks on or off, as inside braces or parentheses.
    fn bracketed(&mut self, has_line_breaks: bool, parse: impl FnOnce(&mut Self)) {
        let before = self.reading;
        self.reading.has_line_breaks = has_line_breaks;
        self.reading.brackets_in_delegate = before.brackets_in_delegate.map(|open| open + 1);
        parse(self);
        self.reading = before;
    }

    /// Runs `parse` one level deeper, or fails when that is too deep.
    fn nested(&mut self, parse: impl FnOnce(&mut Self)) {
        if self.depth >= DEPTH_LIMIT {
            self.fail();
            return;
        }
        self.depth += 1;
        parse(self);
        self.depth -= 1;
    }

    /// Runs `parse` with `?.`, `?:` and `!!` read as two tokens each.
    fn unjoined<T>(&mut self, parse: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.reading;
        self.reading.is_joining = false;
        let result = parse(self);
        self.reading = before;
        result
    }
}
