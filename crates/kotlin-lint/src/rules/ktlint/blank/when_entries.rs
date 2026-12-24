//! `blank-line-between-when-conditions`: all or none of the entries of a `when` stand apart.

use crate::rules::Report;
use crate::rules::format::layout::{advance, newlines};
use crate::rules::psi::{Kind, Psi, Tree};

/// The setting that turns the blank lines off when set to `false`.
const SETTING: &str = "ij_kotlin_line_break_after_multiline_when_entry";
const ADD: &str = "Add a blank line between all when-conditions in case at least one multiline when-condition is found in the statement";
const REMOVE: &str =
    "Unexpected blank lines between when-condition if all when-conditions are single lines";

/// Checks every `when` of the file.
pub(super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let is_wanted = report.config().editorconfig.get(SETTING) != Some("false");
    for when in tree.all(Kind::When) {
        let entries = || {
            when.children()
                .filter(|child| child.kind() == Kind::WhenEntry)
        };
        let should_part = is_wanted && entries().any(is_multiline);
        for entry in entries().skip(1) {
            let space = entry.prev_code().and_then(|previous| {
                let mut leaves = previous.last_leaf().leaves_after();
                leaves.find(|leaf| leaf.is_space())
            });
            if let Some(space) = space
                && (newlines(space.text()) > 1) != should_part
            {
                report.report_at(
                    advance(tree.text(), space.start(), 1),
                    if should_part { ADD } else { REMOVE },
                );
            }
        }
    }
}

/// Whether an entry spans lines or has a comment before it, which counts as much.
fn is_multiline(entry: Psi<'_>) -> bool {
    entry.has_newline()
        || entry
            .before()
            .find(|sibling| !sibling.is_space())
            .is_some_and(|sibling| sibling.kind().is_comment())
}
