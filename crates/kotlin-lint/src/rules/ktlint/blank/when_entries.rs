//! `blank-line-between-when-conditions`: all or none of the entries of a `when` stand apart.

use tree_sitter::Node;

use super::family::{code_end, is_comment};
use crate::rules::Report;
use crate::rules::format::layout::{advance, newlines, run_after};
use crate::rules::format::walk::each_family;
use crate::source::SourceFile;

/// The setting that turns the blank lines off when set to `false`.
const SETTING: &str = "ij_kotlin_line_break_after_multiline_when_entry";
const ADD: &str = "Add a blank line between all when-conditions in case at least one multiline when-condition is found in the statement";
const REMOVE: &str =
    "Unexpected blank lines between when-condition if all when-conditions are single lines";

/// Checks every `when` of `file`.
pub(super) fn blank_line_between(file: &SourceFile, report: &mut Report<'_>) {
    let is_wanted = report.config().editorconfig.get(SETTING) != Some("false");
    each_family(file.root(), &mut |parent, children| {
        if parent.kind() != "when_expression" {
            return;
        }
        let should_part = is_wanted && has_multiline_entry(file, children);
        let mut entries = children
            .iter()
            .filter(|child| child.kind() == "when_entry")
            .peekable();
        while let Some(entry) = entries.next() {
            let Some(next) = entries.peek() else {
                return;
            };
            let gap = first_space(file, code_end(file, *entry), next.start_byte());
            if let Some((offset, has_blank_line)) = gap
                && has_blank_line != should_part
            {
                report.report_at(offset, if should_part { ADD } else { REMOVE });
            }
        }
    });
}

/// Whether an entry spans lines or has a comment before it, which counts as much.
fn has_multiline_entry(file: &SourceFile, children: &[Node<'_>]) -> bool {
    let mut is_after_comment = false;
    children.iter().any(|child| {
        let end = code_end(file, *child);
        let text = file.text.get(child.start_byte()..end).unwrap_or_default();
        let is_multiline = is_after_comment || text.contains('\n');
        is_after_comment = is_comment(*child) || end < child.end_byte();
        child.kind() == "when_entry" && is_multiline
    })
}

/// One symbol into the first whitespace between two entries, and whether it holds a blank line. That whitespace is
/// where the line belongs, even when a comment follows it.
fn first_space(file: &SourceFile, end: usize, next: usize) -> Option<(usize, bool)> {
    let gap = file.text.get(end..next)?;
    let start = end + gap.find(char::is_whitespace)?;
    let space = file.text.get(run_after(&file.text, start))?;
    Some((advance(&file.text, start, 1), newlines(space) > 1))
}
