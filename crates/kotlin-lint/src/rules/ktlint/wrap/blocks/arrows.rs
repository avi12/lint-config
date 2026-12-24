//! `wrapping`: what stands after the arrow of a lambda or a `when` entry that goes over several lines.

use crate::rules::Report;

use super::super::walk::leaves_into;
use super::{closing_of, report_missing_after};
use crate::rules::psi::{Kind, Psi};

pub(super) fn check(arrow: Psi<'_>, report: &mut Report<'_>) {
    let Some(parent) = arrow.parent().filter(|parent| parent.has_newline()) else {
        return;
    };
    let is_exempt = match parent.kind() {
        Kind::FunctionLiteral => false,
        Kind::WhenEntry => arrow.starts_line() || may_continue_on_line(arrow),
        _ => return,
    };
    if is_exempt {
        return;
    }
    let is_followed_by_break = arrow.next_code_leaf().is_some_and(Psi::starts_line);
    if !is_followed_by_break {
        report_missing_after(arrow, report);
    }
}

/// Whether the body of a `when` entry has no line breaks but those inside a pair of brackets it opens on its first line.
fn may_continue_on_line(arrow: Psi<'_>) -> bool {
    let Some(body) = arrow.next_code() else {
        return false;
    };
    let last_on_line = leaves_into(body)
        .find(|leaf| leaf.is_newline_space())
        .and_then(Psi::prev_code_leaf);
    let is_opening = |leaf: &Psi<'_>| closing_of(leaf.kind()).is_some();
    let opening = last_on_line.and_then(|last| {
        if is_opening(&last) {
            return Some(last);
        }
        last.leaves_before()
            .take_while(|leaf| *leaf != arrow)
            .find(is_opening)
    });
    let Some(opening) = opening else {
        return !body.has_newline();
    };
    let closing = closing_of(opening.kind());
    opening
        .after()
        .any(|sibling| Some(sibling.kind()) == closing)
}
