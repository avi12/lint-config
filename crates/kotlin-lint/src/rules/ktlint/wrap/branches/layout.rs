//! `if-else-wrapping`: the branches of an `if` on one line, or each on its own.

use crate::rules::Report;

use super::super::psi::{Kind, Psi, Tree};
use super::super::walk::next_code_leaf_into;

/// The parts of an `if` that can start a line, in order.
const PARTS: [(Kind, &str); 3] = [
    (Kind::Then, "THEN"),
    (Kind::ElseKeyword, "else"),
    (Kind::Else, "ELSE"),
];

/// Where no comment belongs: after the first part and before the second.
const NO_COMMENT_BETWEEN: [(Kind, Kind); 3] = [
    (Kind::RPar, Kind::Then),
    (Kind::Then, Kind::ElseKeyword),
    (Kind::ElseKeyword, Kind::Else),
];

/// The rule `if-else-wrapping`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    for node in tree.all(Kind::IfExpression) {
        check_if(node, report);
        for comment in node.children().filter(|child| child.kind().is_comment()) {
            check_comment(comment, report);
        }
    }
}

fn check_if(node: Psi<'_>, report: &mut Report<'_>) {
    let outer = node
        .ancestors()
        .take_while(|above| matches!(above.kind(), Kind::IfExpression | Kind::Then | Kind::Else))
        .last()
        .unwrap_or(node);
    let is_multiline = outer.has_newline();
    let is_nested = [Kind::Then, Kind::Else]
        .into_iter()
        .filter_map(|branch| outer.child(branch))
        .filter_map(Psi::first_child)
        .any(|first| first.kind() == Kind::IfExpression);
    for (kind, name) in PARTS {
        let Some(part) = node.child(kind) else {
            continue;
        };
        if !is_multiline && part.child(Kind::Block).is_some() {
            report.report_at(
                part.start(),
                format!(
                    "A single line if-statement should be kept simple. The '{name}' may not be wrapped in a block."
                ),
            );
        }
        if is_multiline || is_nested {
            check_part(part, is_multiline, report);
        }
    }
}

fn check_part(part: Psi<'_>, is_multiline: bool, report: &mut Report<'_>) {
    let next = next_code_leaf_into(part).map(Psi::kind);
    let is_before_if = next == Some(Kind::IfKeyword);
    let is_exempt = match (part.kind(), is_multiline) {
        (Kind::Else, _) => is_before_if,
        (Kind::ElseKeyword, true) => is_before_if || next == Some(Kind::LBrace),
        _ => false,
    };
    if is_exempt {
        return;
    }
    let content = part
        .child(Kind::Block)
        .and_then(|block| block.children().find(|child| !is_before_content(*child)));
    let (target, leaf) = content.map_or((part, part.prev_leaf()), |first| (first, Some(first)));
    if leaf.is_some_and(|leaf| !leaf.is_newline_space()) {
        report.report_at(target.start(), "Expected a newline");
    }
}

fn is_before_content(child: Psi<'_>) -> bool {
    let is_space_before_comment = child.is_inline_space()
        && child
            .next_leaf()
            .is_some_and(|leaf| leaf.kind().is_comment());
    child.kind() == Kind::LBrace || child.kind().is_comment() || is_space_before_comment
}

fn check_comment(comment: Psi<'_>, report: &mut Report<'_>) {
    let is_misplaced = NO_COMMENT_BETWEEN.iter().any(|(before, after)| {
        let is_after = comment.before().any(|sibling| sibling.kind() == *before);
        is_after && comment.after().any(|sibling| sibling.kind() == *after)
    });
    if is_misplaced {
        report.report_at(comment.start(), "No comment expected at this location");
    }
}
