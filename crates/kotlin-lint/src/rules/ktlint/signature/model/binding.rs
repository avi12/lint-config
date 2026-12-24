//! Which comments around a declaration the Kotlin parser makes part of it.

use super::leaves::{Kind, Leaves};

/// Which comments above a declaration join it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Above {
    /// A doc comment alone.
    Doc,
    /// A doc comment, or else the plain comments with no blank line between.
    Any,
}

/// The first leaf of the declaration whose first code leaf is `first`.
pub(super) fn start_of(leaves: &Leaves, first: usize, above: Above) -> usize {
    let from = leaves.prev_code(first).map_or(0, |before| before + 1);
    let doc = (from..first)
        .rev()
        .find(|&index| leaves.kind(index) == Some(Kind::Doc));
    if let Some(doc) = doc {
        return doc;
    }
    if above == Above::Doc {
        return first;
    }
    let mut start = first;
    for index in (from..first).rev() {
        if leaves.is_white(index) {
            if leaves.text(index).matches('\n').count() > 1 {
                break;
            }
            continue;
        }
        if index == from || leaves.is_first_on_line(index) {
            start = index;
        }
    }
    start
}

/// The index after the comments that follow `end` on its line and join what ends there.
pub(super) fn end_of(leaves: &Leaves, end: usize) -> usize {
    let mut bound = end;
    for index in end..leaves.len() {
        if leaves.is_comment(index) {
            bound = index + 1;
            continue;
        }
        if !leaves.is_white(index) || leaves.is_line_break(index) {
            break;
        }
    }
    bound
}
