//! How long the line around a node is, measured as ktlint does.

use crate::rules::psi::{Kind, Psi, Tree};

/// The part of a line that counts towards its length: up to a comment that ends it.
#[derive(Clone, Copy)]
pub(super) struct Line<'t> {
    tree: &'t Tree,
    start: usize,
    end: usize,
}

impl<'t> Line<'t> {
    /// The line `node` starts on; a line break inside `node` ends it.
    pub(super) fn around(node: Psi<'t>) -> Self {
        let first = node
            .leaves_before()
            .find(|leaf| {
                let is_break = leaf.has_newline() && !leaf.kind().is_comment();
                is_break || leaf.prev_leaf().is_none()
            })
            .unwrap_or_else(|| node.first_leaf());
        let mut end = first.end();
        for leaf in first.leaves_after() {
            let is_past_node = leaf.start() >= node.first_leaf().start();
            let is_space_before_comment = leaf.is_inline_space()
                && leaf
                    .next_leaf()
                    .is_some_and(|next| next.kind() == Kind::EolComment);
            if is_space_before_comment || leaf.kind() == Kind::EolComment {
                break;
            }
            if is_past_node && leaf != node && leaf.has_newline() {
                end += doc_comment_start(leaf);
                break;
            }
            end = leaf.end();
        }
        Self {
            tree: node.tree(),
            start: first.start(),
            end,
        }
    }

    /// The line up to `offset`, when that is on it.
    pub(super) fn until(self, offset: usize) -> Self {
        if offset < self.start {
            return self;
        }
        Self {
            end: self.end.min(offset),
            ..self
        }
    }

    /// Its length in UTF-16 units, as ktlint counts.
    pub(super) fn length(self) -> usize {
        self.tree
            .slice(self.start, self.end)
            .trim_start_matches(['\r', '\n'])
            .lines()
            .next()
            .map_or(0, utf16_length)
    }
}

/// How much of a comment that goes over lines still is on the line: the opening of a `/**`.
fn doc_comment_start(leaf: Psi<'_>) -> usize {
    if leaf.kind() != Kind::DocComment {
        return 0;
    }
    leaf.text()
        .lines()
        .next()
        .map_or(0, |line| line.trim_end().len())
}

/// The length of `text` as Kotlin counts it.
pub(super) fn utf16_length(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}
