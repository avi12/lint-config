//! `argument-list-wrapping`: arguments all on one line, or each on its own.

use crate::rules::Report;

use super::super::lines::Line;
use super::super::walk::limit;
use crate::rules::psi::{Kind, Psi, Tree};

/// From how many arguments on a list may be wrapped at will.
const IGNORE_FROM_KEY: &str =
    "ktlint_argument_list_wrapping_ignore_when_parameter_count_greater_or_equal_than";

/// The rule `argument-list-wrapping`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let max_line_length = report.config().max_line_length();
    let ignore_above = limit(report.config(), IGNORE_FROM_KEY, usize::MAX);
    for list in tree.all(Kind::ValueArgumentList) {
        let count = list
            .children()
            .filter(|child| child.kind() == Kind::ValueArgument)
            .count();
        let is_empty = list
            .first_child()
            .and_then(Psi::next)
            .is_some_and(|second| second.kind() == Kind::RPar);
        if is_empty || count > ignore_above {
            continue;
        }
        let is_too_long = || !list.has_newline() && Line::around(list).length() > max_line_length;
        if has_line_break_outside_lambda(list) || is_too_long() {
            for child in list.children() {
                check_child(child, report);
            }
        }
    }
}

fn check_child(child: Psi<'_>, report: &mut Report<'_>) {
    let message = match child.kind() {
        Kind::LPar if child.starts_line() => "Unnecessary newline before \"(\"",
        Kind::ValueArgument if !starts_line_after_comments(child) => {
            "Argument should be on a separate line (unless all arguments can fit a single line)"
        }
        Kind::RPar if !starts_line_after_comments(child) => "Missing newline before \")\"",
        _ => return,
    };
    report.report_at(child.start(), message);
}

fn starts_line_after_comments(node: Psi<'_>) -> bool {
    node.leaves_before()
        .take_while(|leaf| !leaf.is_code())
        .any(|leaf| {
            // A doc comment of several lines holds line breaks of its own
            leaf.is_newline_space() || (leaf.kind() == Kind::DocComment && leaf.has_newline())
        })
}

/// Whether a line break stands in `node` other than inside a nested call, lambda or the like.
fn has_line_break_outside_lambda(node: Psi<'_>) -> bool {
    node.has_newline()
        && node.children().any(|child| match child.kind() {
            Kind::Whitespace | Kind::CollectionLiteralExpression => child.has_newline(),
            Kind::ValueArgument => child.children().any(has_line_break_outside_lambda),
            _ => false,
        })
}
