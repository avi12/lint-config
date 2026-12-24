//! Blank lines in lists and in chains of calls.

use crate::rules::Report;
use crate::rules::format::layout::{advance, newlines};
use crate::rules::psi::{Kind, Psi, Tree};

/// The words ktlint has for each list.
const fn list_name(kind: Kind) -> Option<&'static str> {
    match kind {
        Kind::SuperTypeList => Some("super type list"),
        Kind::TypeArgumentList => Some("type argument list"),
        Kind::TypeConstraintList => Some("type constraint list"),
        Kind::TypeParameterList => Some("type parameter list"),
        Kind::ValueArgumentList => Some("value argument list"),
        Kind::ValueParameterList => Some("value parameter list"),
        _ => None,
    }
}

/// The whitespace with a blank line in it.
fn blank_gaps(tree: &Tree) -> impl Iterator<Item = Psi<'_>> {
    tree.all(Kind::Whitespace)
        .filter(|space| newlines(space.text()) > 1)
}

/// `no-blank-line-in-list`: in a list, or right before or after one.
pub(super) fn no_blank_line_in_list(tree: &Tree, report: &mut Report<'_>) {
    for space in blank_gaps(tree) {
        let name = [space.parent(), space.next(), space.prev()]
            .into_iter()
            .flatten()
            .find_map(|near| list_name(near.kind()));
        if let Some(name) = name {
            report.report_at(
                advance(tree.text(), space.start(), 1),
                format!("Unexpected blank line(s) in {name}"),
            );
        }
    }
}

/// `no-blank-lines-in-chained-method-calls`.
pub(super) fn no_blank_line_in_chain(tree: &Tree, report: &mut Report<'_>) {
    for space in blank_gaps(tree) {
        let text = space.text();
        let has_empty_line = text.contains("\n\n") || text.contains("\n\r\n");
        if has_empty_line && space.is_in(Kind::DotQualifiedExpression) {
            report.report_at(
                advance(tree.text(), space.start(), 1),
                "Needless blank line(s)",
            );
        }
    }
}
