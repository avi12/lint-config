//! `op-spacing` and `unary-op-spacing`.

use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// The operators that stand between two spaces.
const fn is_spaced(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::AndAnd
            | Kind::Arrow
            | Kind::Div
            | Kind::DivEq
            | Kind::Elvis
            | Kind::Assign
            | Kind::EqEq
            | Kind::EqEqEq
            | Kind::ExclEq
            | Kind::ExclEqEq
            | Kind::CloseAngle
            | Kind::GtEq
            | Kind::OpenAngle
            | Kind::LtEq
            | Kind::Minus
            | Kind::MinusEq
            | Kind::Mul
            | Kind::MulEq
            | Kind::OrOr
            | Kind::Perc
            | Kind::PercEq
            | Kind::Plus
            | Kind::PlusEq
    )
}

/// The symbols that are operators only where Kotlin says so: they also enclose types and stand for `import *`.
const fn has_other_uses(kind: Kind) -> bool {
    matches!(kind, Kind::OpenAngle | Kind::CloseAngle | Kind::Mul)
}

/// `op-spacing`: spaces on both sides of an operator between two operands.
pub(super) fn operator_spacing(tree: &Tree, report: &mut Report<'_>) {
    for leaf in tree.nodes().filter(|node| is_operator(*node)) {
        let is_spaced = |near: Option<Psi<'_>>| near.is_some_and(Psi::is_space);
        let place = match (is_spaced(leaf.prev_leaf()), is_spaced(leaf.next_leaf())) {
            (false, false) => "around",
            (false, true) => "before",
            (true, false) => "after",
            (true, true) => continue,
        };
        let offset = if place == "after" {
            leaf.end()
        } else {
            leaf.start()
        };
        report.report_at(
            offset,
            format!("Missing spacing {place} \"{}\"", leaf.text()),
        );
    }
}

fn is_operator(node: Psi<'_>) -> bool {
    let kind = node.kind();
    let is_reference = node.is_in(Kind::OperationReference);
    let is_infix_name = kind == Kind::Identifier && is_reference;
    let is_symbol = is_spaced(kind) && (is_reference || !has_other_uses(kind));
    (is_infix_name || is_symbol) && !is_unary(node)
}

fn is_unary(node: Psi<'_>) -> bool {
    node.ancestors()
        .find(|above| above.kind() == Kind::OperationReference)
        .is_some_and(|reference| reference.is_in(Kind::PrefixExpression))
}

/// `unary-op-spacing`: no space between a unary operator and its operand.
pub(super) fn unary_operator_spacing(tree: &Tree, report: &mut Report<'_>) {
    let is_unary = |kind| matches!(kind, Kind::PrefixExpression | Kind::PostfixExpression);
    for node in tree.nodes().filter(|node| is_unary(node.kind())) {
        let has_comment = node.children().any(|child| child.kind().is_comment());
        let space = node.child(Kind::Whitespace).filter(|_| !has_comment);
        if let Some(space) = space {
            let text = node.text().replace('\n', "\\n");
            report.report_at(space.start(), format!("Unexpected spacing in {text}"));
        }
    }
}
