//! `multiline-expression-wrapping`: an expression that goes over lines starts on a line of its own.

use crate::rules::Report;

use super::super::psi::{Kind, Psi, Tree};

/// Where the body of `fun name() = body` starts; `default` leaves it alone (the official code style wraps it).
const BODY_WRAPPING_KEY: &str = "ktlint_function_signature_body_expression_wrapping";

/// The expressions looked at, apart from binary ones.
const CHAINABLE: [Kind; 13] = [
    Kind::ArrayAccessExpression,
    Kind::BinaryWithType,
    Kind::CallExpression,
    Kind::DotQualifiedExpression,
    Kind::IfExpression,
    Kind::IsExpression,
    Kind::ObjectLiteral,
    Kind::PrefixExpression,
    Kind::PostfixExpression,
    Kind::ReferenceExpression,
    Kind::SafeAccessExpression,
    Kind::Try,
    Kind::When,
];

/// The rule `multiline-expression-wrapping`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let are_bodies_exempt = report.config().editorconfig.get(BODY_WRAPPING_KEY) == Some("default");
    // The first operand of an operator starts where the whole does, which is reported once
    let mut last_reported = None;
    for node in tree.nodes().filter(|node| is_whole_expression(*node)) {
        let is_reported = last_reported == Some(node.start());
        if is_reported || !node.has_newline() || !must_start_line(node, are_bodies_exempt) {
            continue;
        }
        let is_misplaced = node
            .leaves_before()
            .find(|leaf| !leaf.kind().is_comment())
            .is_some_and(|leaf| !leaf.is_newline_space());
        if is_misplaced && has_inner_line_break(node) {
            last_reported = Some(node.start());
            report.report_at(
                node.start(),
                "A multiline expression should start on a new line",
            );
        }
    }
}

/// Whether `node` is an expression that is not itself a link of a longer one.
fn is_whole_expression(node: Psi<'_>) -> bool {
    if node.kind() == Kind::BinaryExpression {
        return !node.is_in(Kind::BinaryExpression);
    }
    if !CHAINABLE.contains(&node.kind()) {
        return false;
    }
    let is_spread = node.is_in(Kind::ValueArgument)
        && node
            .prev_code_leaf()
            .is_some_and(|leaf| leaf.kind() == Kind::Mul);
    let is_link = node
        .parent()
        .is_some_and(|parent| CHAINABLE.contains(&parent.kind()));
    !is_spread && !is_link
}

/// Whether a line break stands in `node`, one inside its last leaf aside.
fn has_inner_line_break(node: Psi<'_>) -> bool {
    let last = node.last_leaf();
    node.leaves_from()
        .take_while(|leaf| *leaf != last)
        .any(|leaf| {
            let can_break = matches!(
                leaf.kind(),
                Kind::Whitespace | Kind::RegularStringPart | Kind::DocComment
            );
            can_break && leaf.has_newline()
        })
}

fn must_start_line(node: Psi<'_>, are_bodies_exempt: bool) -> bool {
    let is_after_arrow = || {
        node.prev_code_leaf()
            .is_some_and(|leaf| leaf.kind() == Kind::Arrow)
    };
    node.is_in(Kind::ValueArgument)
        || is_assigned(node, are_bodies_exempt)
        || starts_lambda(node)
        || is_after_arrow()
}

fn is_assigned(node: Psi<'_>, are_bodies_exempt: bool) -> bool {
    let Some(before) = node.prev_code() else {
        return false;
    };
    let is_operator = matches!(before.kind(), Kind::Assign | Kind::OperationReference);
    let is_elvis = before
        .first_child()
        .is_some_and(|operator| operator.kind() == Kind::Elvis);
    if !is_operator || is_elvis {
        return false;
    }
    let is_after_wrapped_parameters = || {
        before
            .prev_code_leaf()
            .is_some_and(|leaf| leaf.kind() == Kind::RPar && leaf.starts_line())
    };
    !before.is_in(Kind::Fun) || !(are_bodies_exempt || is_after_wrapped_parameters())
}

fn starts_lambda(node: Psi<'_>) -> bool {
    let block = node.parent().filter(|parent| {
        let is_first = parent.first_child() == Some(node);
        parent.kind() == Kind::Block && is_first
    });
    block.is_some_and(|block| block.is_in(Kind::FunctionLiteral))
}
