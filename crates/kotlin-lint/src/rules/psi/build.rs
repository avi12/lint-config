//! Turns what the parser recognised into a [`Tree`], giving each comment and space its place.

use super::kind::Kind;
use super::lexer::{Lexed, Token};
use super::tree::Tree;

/// Which comments next to a composite belong to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Binding {
    /// None.
    Tight,
    /// Those after it on its last line.
    Trailing,
    /// The doc comment before it, and those after it on its last line.
    Documented,
    /// The comments on their own lines right before it, and those after it on its last line.
    Commented,
    /// All (the statements of a lambda or a script).
    All,
}

/// A node as the parser made it, without trivia.
#[derive(Clone, Copy, Debug)]
pub(super) struct Raw {
    pub(super) kind: Kind,
    pub(super) binding: Binding,
    /// Its bytes, for a leaf.
    pub(super) start: usize,
    pub(super) end: usize,
    /// Its first token, and the one after its last.
    pub(super) first_token: usize,
    pub(super) end_token: usize,
    pub(super) first_child: Option<usize>,
    pub(super) next: Option<usize>,
}

struct Builder<'s> {
    text: &'s str,
    raw: &'s [Raw],
    lexed: &'s Lexed,
    /// The next trivia token to place.
    cursor: usize,
    tree: Tree,
    parent: Option<usize>,
}

/// The tree of `text` under the raw node `root`.
pub(super) fn build(text: &str, raw: &[Raw], root: usize, lexed: &Lexed) -> Tree {
    let mut builder = Builder {
        text,
        raw,
        lexed,
        cursor: 0,
        tree: Tree::new(text),
        parent: None,
    };
    let Some(file) = raw.get(root) else {
        return builder.tree;
    };
    let id = builder.open(file.kind);
    builder.children(file.first_child);
    builder.flush(lexed.trivia.len());
    builder.close(id);
    builder.tree
}

impl Builder<'_> {
    fn open(&mut self, kind: Kind) -> usize {
        let id = self.tree.push(kind, self.parent);
        self.parent = Some(id);
        id
    }

    fn close(&mut self, id: usize) {
        self.parent = self.tree.finish(id);
    }

    fn leaf(&mut self, kind: Kind, start: usize, end: usize) {
        let id = self.tree.push(kind, self.parent);
        self.tree.finish_leaf(id, start, end);
    }

    /// Places the trivia up to number `end` in the open node.
    fn flush(&mut self, end: usize) {
        while self.cursor < end {
            if let Some(trivia) = self.lexed.trivia.get(self.cursor).copied() {
                self.leaf(trivia.kind, trivia.start, trivia.end);
            }
            self.cursor += 1;
        }
    }

    /// The trivia not placed yet that comes before the token `token`.
    fn pending(&self, token: usize) -> &[Token] {
        let end = self
            .lexed
            .tokens
            .get(token)
            .map_or(self.cursor, |next| next.trivia_end.max(self.cursor));
        self.lexed.trivia.get(self.cursor..end).unwrap_or_default()
    }

    fn children(&mut self, first: Option<usize>) {
        let mut current = first.and_then(|id| self.raw.get(id)).copied();
        while let Some(raw) = current {
            self.place(raw);
            current = raw.next.and_then(|id| self.raw.get(id)).copied();
        }
    }

    fn place(&mut self, raw: Raw) {
        let pending = self.pending(raw.first_token);
        let before = self.edge_before(raw.binding, pending);
        self.flush(self.cursor + before);
        let is_empty_block = raw.binding == Binding::All && raw.first_child.is_none();
        if raw.first_child.is_none() && !is_empty_block {
            self.leaf(raw.kind, raw.start, raw.end);
            return;
        }
        if is_empty_block && edge_after(raw.binding, self.pending(raw.end_token), self.text) == 0 {
            return;
        }
        let id = self.open(raw.kind);
        self.children(raw.first_child);
        let after = edge_after(raw.binding, self.pending(raw.end_token), self.text);
        self.flush(self.cursor + after);
        self.close(id);
    }

    /// How many of the `pending` trivia before a node stay out of it.
    fn edge_before(&self, binding: Binding, pending: &[Token]) -> usize {
        let doc = || {
            pending
                .iter()
                .rposition(|token| token.kind == Kind::DocComment)
        };
        match binding {
            Binding::Tight | Binding::Trailing => pending.len(),
            Binding::Documented => doc().unwrap_or(pending.len()),
            Binding::Commented => doc().unwrap_or_else(|| self.first_own_comment(pending)),
            Binding::All => usize::from(
                pending
                    .first()
                    .is_some_and(|token| token.kind == Kind::Whitespace),
            ),
        }
    }

    /// Where the comments that stand on lines of their own right above a declaration start.
    fn first_own_comment(&self, pending: &[Token]) -> usize {
        let breaks = |token: &Token| {
            let piece = self.text.get(token.start..token.end).unwrap_or_default();
            piece.matches('\n').count()
        };
        let mut found = pending.len();
        for (index, token) in pending.iter().enumerate().rev() {
            if token.kind == Kind::Whitespace {
                if breaks(token) > 1 {
                    break;
                }
                continue;
            }
            let previous = index.checked_sub(1).and_then(|before| pending.get(before));
            let is_on_own_line =
                previous.is_none_or(|before| before.kind == Kind::Whitespace && breaks(before) > 0);
            if is_on_own_line {
                found = index;
            }
        }
        found
    }
}

/// How many of the `pending` trivia after a node go into it.
fn edge_after(binding: Binding, pending: &[Token], text: &str) -> usize {
    match binding {
        Binding::Tight => 0,
        Binding::All => {
            let is_space_last = pending
                .last()
                .is_some_and(|token| token.kind == Kind::Whitespace);
            pending.len() - usize::from(is_space_last)
        }
        Binding::Trailing | Binding::Documented | Binding::Commented => pending
            .iter()
            .take_while(|token| {
                let piece = text.get(token.start..token.end).unwrap_or_default();
                let is_break = token.kind == Kind::Whitespace && piece.contains('\n');
                // A doc comment belongs to what comes after it
                !is_break && token.kind != Kind::DocComment
            })
            .enumerate()
            .filter(|(_, token)| token.kind != Kind::Whitespace)
            .last()
            .map_or(0, |(index, _)| index + 1),
    }
}
