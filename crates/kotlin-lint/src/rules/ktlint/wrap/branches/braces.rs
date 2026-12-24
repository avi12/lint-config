//! `if-else-bracing`, `multiline-if-else`, `multiline-loop` and `no-line-break-after-else`.

use crate::rules::Report;

use super::super::psi::{Kind, Psi, Tree};

const MISSING_BRACES: &str = "Missing { ... }";

/// The rule `if-else-bracing`.
pub(in super::super) fn check_if_braces(tree: &Tree, report: &mut Report<'_>) {
    for node in tree.all(Kind::IfExpression) {
        let branches = node.child(Kind::Then).zip(node.child(Kind::Else));
        let Some((then_branch, else_branch)) = branches else {
            continue;
        };
        let has_braces_around = node
            .parent()
            .filter(|parent| parent.kind() == Kind::Else)
            .and_then(Psi::parent)
            .is_some_and(has_braces);
        let (is_then_braced, is_else_braced) = (has_braces(then_branch), has_braces(else_branch));
        if !has_braces_around && !is_then_braced && !is_else_braced {
            continue;
        }
        let is_else_if = else_branch
            .first_child()
            .is_some_and(|child| child.kind() == Kind::IfExpression);
        if !is_then_braced {
            report_branch(then_branch, report);
        }
        if !is_else_braced && !is_else_if {
            report_branch(else_branch, report);
        }
    }
}

fn report_branch(branch: Psi<'_>, report: &mut Report<'_>) {
    report.report_at(
        branch.start(),
        "All branches of the if statement should be wrapped between braces if at least one branch is wrapped between \
         braces",
    );
}

/// Whether `node` starts with a block, or with an `if` one of whose branches does.
fn has_braces(node: Psi<'_>) -> bool {
    let first = std::iter::successors(Some(node), |node| node.first_child())
        .find(|node| matches!(node.kind(), Kind::Block | Kind::IfExpression));
    let Some(first) = first else {
        return false;
    };
    let has_braced_branch = || {
        [Kind::Then, Kind::Else]
            .into_iter()
            .filter_map(|branch| first.child(branch))
            .any(has_braces)
    };
    first.kind() == Kind::Block || has_braced_branch()
}

/// The rule `multiline-if-else`.
pub(in super::super) fn check_multiline_if(tree: &Tree, report: &mut Report<'_>) {
    for branch in tree.nodes() {
        let is_else = branch.kind() == Kind::Else;
        if !is_else && branch.kind() != Kind::Then {
            continue;
        }
        let Some(body) = branch.first_child() else {
            continue;
        };
        let continues_if = matches!(
            body.kind(),
            Kind::BinaryExpression | Kind::DotQualifiedExpression
        ) && body
            .first_child()
            .is_some_and(|first| first.kind() == Kind::IfExpression);
        let is_braced = body.kind() == Kind::Block;
        if is_braced || (is_else && continues_if) || is_simple_branch(branch, body) {
            continue;
        }
        report.report_at(body.start(), MISSING_BRACES);
    }
}

/// Whether `body` may stay without braces, as it follows on the same line of a simple `if`.
fn is_simple_branch(branch: Psi<'_>, body: Psi<'_>) -> bool {
    if branch.prev().is_some_and(Psi::has_newline) {
        return false;
    }
    let is_plain_if = branch
        .parent()
        .is_some_and(|parent| !parent.has_newline() && !parent.is_in(Kind::Else));
    body.kind() == Kind::IfExpression || is_plain_if
}

/// The rule `multiline-loop`.
pub(in super::super) fn check_loops(tree: &Tree, report: &mut Report<'_>) {
    for body in tree.all(Kind::Body) {
        let is_braced = body
            .first_child()
            .is_none_or(|first| first.kind() == Kind::Block);
        if !is_braced && body.parent().is_some_and(Psi::has_newline) {
            report.report_at(body.start(), MISSING_BRACES);
        }
    }
}

/// The rule `no-line-break-after-else`.
pub(in super::super) fn check_else(tree: &Tree, report: &mut Report<'_>) {
    for word in tree.all(Kind::ElseKeyword) {
        let Some(space) = word.next_leaf().filter(|space| space.is_newline_space()) else {
            continue;
        };
        let goes_on = space
            .next_leaf()
            .is_some_and(|leaf| matches!(leaf.kind(), Kind::IfKeyword | Kind::LBrace));
        if goes_on {
            report.report_at(space.start() + 1, "Unexpected line break after \"else\"");
        }
    }
}
