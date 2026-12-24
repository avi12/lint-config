//! `max-line-length`.

use std::ops::Range;

use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// Checks every line of the file by the leaf that ends it.
pub(super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let limit = report.config().max_line_length();
    for line in lines(tree.text()).filter(|line| line.len() > limit) {
        let Some(last) = last_leaf(tree, &line) else {
            continue;
        };
        let start = first_leaf(last).start();
        let leaves = tree.slice(start, last.end());
        if is_too_long(leaves, limit) && !is_exempt(last) {
            report.report_past(
                start,
                limit + 1,
                format!("Exceeded max line length ({limit})"),
            );
        }
    }
}

/// The byte range of each line, without its line end.
fn lines(text: &str) -> impl Iterator<Item = Range<usize>> {
    text.split_inclusive('\n').scan(0, |offset, line| {
        let start = *offset;
        *offset += line.len();
        Some(start..start + line.trim_end_matches(['\n', '\r']).len())
    })
}

/// The leaf of code or comment that ends `line`; `None` when the line ends inside one.
fn last_leaf<'t>(tree: &'t Tree, line: &Range<usize>) -> Option<Psi<'t>> {
    let leaf = tree.leaf_before(line.end)?;
    let last = if leaf.is_space() {
        leaf.prev_leaf()?
    } else {
        leaf
    };
    let is_on_line = last.end() > line.start;
    let ends_line = last.next_leaf().is_none_or(Psi::is_newline_space);
    (is_on_line && ends_line).then_some(last)
}

/// The first leaf of the line that `last` ends: the space or the piece of a string that breaks the line before.
fn first_leaf(last: Psi<'_>) -> Psi<'_> {
    last.leaves_before()
        .find(|leaf| {
            let has_break = leaf.has_newline() && !leaf.kind().is_comment();
            has_break || leaf.prev_leaf().is_none()
        })
        .unwrap_or(last)
}

/// Whether the leaves of a line are too long together; ktlint stops at the first line break after the ones they open
/// with.
fn is_too_long(leaves: &str, limit: usize) -> bool {
    leaves
        .trim_start_matches(['\n', '\r'])
        .split(['\n', '\r'])
        .next()
        .is_some_and(|line| line.encode_utf16().count() > limit)
}

/// Whether the line that `last` ends may be as long as it likes.
fn is_exempt(last: Psi<'_>) -> bool {
    let is_header = last
        .ancestors()
        .any(|above| matches!(above.kind(), Kind::PackageDirective | Kind::ImportDirective));
    let is_lone_comment = last.kind().is_comment() && is_first_on_line(last);
    let is_after_lone_string =
        last.kind() == Kind::Comma && last.prev_leaf().is_some_and(ends_lone_string);
    is_header
        || last.kind() == Kind::DocComment
        || is_lone_comment
        || is_in_raw_lines(last)
        || ends_lone_string(last)
        || is_after_lone_string
}

fn is_first_on_line(node: Psi<'_>) -> bool {
    node.prev_leaf().is_none_or(Psi::is_newline_space)
}

/// Whether the leaf is part of a raw string over several lines.
fn is_in_raw_lines(leaf: Psi<'_>) -> bool {
    leaf.ancestors()
        .find(|above| above.kind() == Kind::StringTemplate)
        .is_some_and(|string| string.text().starts_with("\"\"\"") && string.has_newline())
}

/// Whether the leaf belongs to a string that is the first thing on its line.
fn ends_lone_string(leaf: Psi<'_>) -> bool {
    leaf.parent()
        .filter(|string| string.kind() == Kind::StringTemplate)
        .is_some_and(is_first_on_line)
}
