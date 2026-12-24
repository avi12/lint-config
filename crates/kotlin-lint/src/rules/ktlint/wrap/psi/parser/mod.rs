//! A recursive descent parser that follows Kotlin's own (`KotlinParsing`, `KotlinExpressionParsing`) step by step.
//!
//! It gives up on the first syntax error: ktlint checks no rule on such a file.

mod calls;
mod classes;
mod control;
mod declarations;
mod expressions;
mod literals;
mod modifiers;
mod types;

use super::build::{Binding, Raw, build};
use super::kind::Kind;
use super::lexer::{Token, lex};
use super::tree::Tree;

/// The tree of `text`, or `None` when it has a syntax error.
pub(super) fn parse(text: &str, is_script: bool) -> Option<Tree> {
    let lexed = lex(text);
    if lexed.has_failed {
        return None;
    }
    let mut parser = Parser {
        text,
        tokens: &lexed.tokens,
        position: 0,
        is_half: false,
        limit: None,
        raw: Vec::with_capacity(lexed.tokens.len() * 2),
        pending: Vec::new(),
        newlines: Vec::new(),
        by_clause: None,
        has_failed: false,
    };
    parser.file(is_script);
    if parser.has_failed {
        return None;
    }
    let root = parser.pending.first().copied()?;
    let raw = parser.raw;
    Some(build(text, &raw, root, &lexed))
}

/// Where a receiver type stops: before the dot in front of the name.
#[derive(Clone, Copy)]
struct Limit {
    position: usize,
    /// The dot is the second half of a `?.`.
    is_half: bool,
}

struct Parser<'s> {
    text: &'s str,
    tokens: &'s [Token],
    position: usize,
    /// Whether the first character of a `?.` or `!!` is already taken.
    is_half: bool,
    limit: Option<Limit>,
    raw: Vec<Raw>,
    /// Nodes that wait for a parent.
    pending: Vec<usize>,
    /// Whether line breaks end an expression here, innermost last.
    newlines: Vec<bool>,
    /// How deep the clause after `by` in a class header started: a lambda there would be the class body.
    by_clause: Option<usize>,
    has_failed: bool,
}

/// A place to go back to.
struct Checkpoint {
    position: usize,
    is_half: bool,
    raw: usize,
    pending: usize,
    newlines: usize,
    has_failed: bool,
}

impl<'s> Parser<'s> {
    fn token(&self, ahead: usize) -> Option<&'s Token> {
        self.tokens.get(self.position + ahead)
    }

    fn is_past_limit(&self, ahead: usize) -> bool {
        self.limit.is_some_and(|limit| {
            let position = self.position + ahead;
            let is_first_half =
                position == limit.position && limit.is_half && !(self.is_half && ahead == 0);
            position >= limit.position && !is_first_half
        })
    }

    /// The kind of the current token.
    fn current(&self) -> Kind {
        self.ahead(0)
    }

    /// The kind of the token `count` after the current one.
    fn ahead(&self, count: usize) -> Kind {
        if self.has_failed || self.is_past_limit(count) {
            return Kind::Eof;
        }
        let kind = self.token(count).map_or(Kind::Eof, |token| token.kind);
        if count > 0 || !self.is_half {
            return kind;
        }
        match kind {
            Kind::SafeAccess => Kind::Dot,
            Kind::ExclExcl => Kind::Excl,
            other => other,
        }
    }

    fn is_at(&self, kind: Kind) -> bool {
        self.current() == kind
    }

    /// The text of the token `count` after the current one, when it is a name.
    fn word_ahead(&self, count: usize) -> &'s str {
        if self.ahead(count) != Kind::Identifier {
            return "";
        }
        self.token(count)
            .and_then(|token| self.text.get(token.start..token.end))
            .unwrap_or_default()
    }

    /// Whether the current token is the soft keyword `word`.
    fn is_at_word(&self, word: &str) -> bool {
        self.word_ahead(0) == word
    }

    fn has_newline_before(&self) -> bool {
        let is_counted = self.newlines.last().copied().unwrap_or(true);
        is_counted && !self.is_half && self.token(0).is_some_and(|token| token.is_after_newline)
    }

    /// Whether a statement may end here.
    fn is_at_line_end(&self) -> bool {
        matches!(self.current(), Kind::Eof | Kind::Semicolon) || self.has_newline_before()
    }

    /// Whether the token after the current one follows without a space.
    fn is_next_adjacent(&self) -> bool {
        match (self.token(0), self.token(1)) {
            (Some(current), Some(next)) => current.end == next.start,
            _ => false,
        }
    }

    fn fail(&mut self) {
        self.has_failed = true;
    }

    fn bump(&mut self) {
        self.bump_as(self.current());
    }

    /// Takes the current token as a leaf of `kind`.
    fn bump_as(&mut self, kind: Kind) {
        let Some(token) = self.token(0).filter(|_| self.current() != Kind::Eof) else {
            self.fail();
            return;
        };
        let start = token.start + usize::from(self.is_half);
        self.push_leaf(kind, start, token.end);
        self.position += 1;
        self.is_half = false;
    }

    /// Takes the first character of a `?.` or `!!` as a leaf of `kind`.
    fn bump_half(&mut self, kind: Kind) {
        if let Some(token) = self.token(0) {
            self.push_leaf(kind, token.start, token.start + 1);
            self.is_half = true;
        }
    }

    fn push_leaf(&mut self, kind: Kind, start: usize, end: usize) {
        self.pending.push(self.raw.len());
        self.raw.push(Raw {
            kind,
            binding: Binding::Tight,
            start,
            end,
            first_token: self.position,
            end_token: self.position + 1,
            first_child: None,
            next: None,
        });
    }

    /// Takes the current token when it is `kind`; anything else is a syntax error.
    fn expect(&mut self, kind: Kind) {
        if self.is_at(kind) {
            self.bump();
        } else {
            self.fail();
        }
    }

    /// Takes the current token when it is `kind`.
    fn accept(&mut self, kind: Kind) -> bool {
        let is_here = self.is_at(kind);
        if is_here {
            self.bump();
        }
        is_here
    }

    /// Where a composite node starts, for a later [`Self::done`].
    fn mark(&self) -> usize {
        self.pending.len()
    }

    /// Puts everything since `mark` in a node of `kind`; nothing when that is empty.
    fn done(&mut self, mark: usize, kind: Kind) {
        self.done_bound(mark, kind, Binding::Tight);
    }

    fn done_bound(&mut self, mark: usize, kind: Kind, binding: Binding) {
        let children = self.pending.get(mark..).unwrap_or_default();
        let first_child = children.first().copied();
        if first_child.is_none() && binding != Binding::All {
            return;
        }
        for (child, next) in children.iter().zip(children.iter().skip(1)) {
            if let Some(raw) = self.raw.get_mut(*child) {
                raw.next = Some(*next);
            }
        }
        if let Some(raw) = children.last().and_then(|last| self.raw.get_mut(*last)) {
            raw.next = None;
        }
        let first_token = first_child
            .and_then(|id| self.raw.get(id))
            .map_or(self.position, |raw| raw.first_token);
        self.pending.truncate(mark);
        self.pending.push(self.raw.len());
        self.raw.push(Raw {
            kind,
            binding,
            start: 0,
            end: 0,
            first_token,
            end_token: self.position,
            first_child,
            next: None,
        });
    }

    fn checkpoint(&self) -> Checkpoint {
        Checkpoint {
            position: self.position,
            is_half: self.is_half,
            raw: self.raw.len(),
            pending: self.pending.len(),
            newlines: self.newlines.len(),
            has_failed: self.has_failed,
        }
    }

    fn restore(&mut self, checkpoint: &Checkpoint) {
        self.position = checkpoint.position;
        self.is_half = checkpoint.is_half;
        self.raw.truncate(checkpoint.raw);
        self.pending.truncate(checkpoint.pending);
        self.newlines.truncate(checkpoint.newlines);
        self.has_failed = checkpoint.has_failed;
    }

    /// Takes a name as a node of its own.
    fn reference(&mut self) {
        let mark = self.mark();
        self.expect(Kind::Identifier);
        self.done(mark, Kind::ReferenceExpression);
    }
}
