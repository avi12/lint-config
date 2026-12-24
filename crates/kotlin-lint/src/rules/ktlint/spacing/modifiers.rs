//! `modifier-list-spacing`.

use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// Checks what stands behind every modifier, the last one of a list included.
pub(super) fn check(tree: &Tree, report: &mut Report<'_>) {
    for list in tree.all(Kind::ModifierList) {
        let parts = list.children().chain(std::iter::once(list));
        let mut last_reported = None;
        for part in parts.filter(|part| !part.is_space()) {
            let Some(space) = space_after(part) else {
                continue;
            };
            let message = message_for(part, space);
            if let Some(message) = message.filter(|_| last_reported != Some(space.start())) {
                last_reported = Some(space.start());
                report.report_at(space.start(), message);
            }
        }
    }
}

/// The space behind `part`, those before a comment passed over; a line break behind a comment is fine as it is.
fn space_after(part: Psi<'_>) -> Option<Psi<'_>> {
    let is_comment = |leaf: Option<Psi<'_>>| leaf.is_some_and(|leaf| leaf.kind().is_comment());
    part.after()
        .find(|next| next.is_space() && !is_comment(next.next_leaf()))
        .filter(|space| !(space.has_newline() && is_comment(space.prev_leaf())))
}

fn message_for(part: Psi<'_>, space: Psi<'_>) -> Option<&'static str> {
    let kind = if part.kind() == Kind::ModifierList {
        part.last_child().map(Psi::kind)
    } else {
        Some(part.kind())
    };
    let text = space.text().replace('\r', "");
    match kind {
        Some(Kind::Annotation | Kind::AnnotationEntry) => {
            let is_split = text.contains('\n') || text == " ";
            if text.contains("\n\n") {
                Some("Single newline expected after annotation")
            } else {
                (!is_split).then_some("Single whitespace or newline expected after annotation")
            }
        }
        Some(Kind::ContextReceiverList) => {
            (!text.contains('\n')).then_some("Single newline expected after context receiver list")
        }
        _ => (text != " ").then_some("Single whitespace expected after modifier"),
    }
}
