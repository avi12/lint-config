//! `when-entry-bracing`: braces around every body of a `when`, or around none.

use crate::rules::Report;

use super::super::psi::{Kind, Psi, Tree};

/// The rule `when-entry-bracing`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    for when in tree.all(Kind::When) {
        let arrows = || {
            when.children()
                .filter(|child| child.kind() == Kind::WhenEntry)
                .filter_map(|entry| entry.child(Kind::Arrow))
        };
        let needs_braces =
            |arrow: Psi<'_>| has_block(arrow) || arrow.after().any(Psi::is_newline_space);
        if !arrows().any(needs_braces) {
            continue;
        }
        for arrow in arrows().filter(|arrow| !has_block(*arrow)) {
            let body = arrow
                .after()
                .find(|sibling| !sibling.is_space())
                .unwrap_or(arrow);
            report.report_at(
                body.start(),
                "Body of when entry should be surrounded by braces if any when entry body is surrounded by braces or \
                 has a multiline body",
            );
        }
    }
}

fn has_block(arrow: Psi<'_>) -> bool {
    arrow.after().any(|sibling| sibling.kind() == Kind::Block)
}
