//! `UnusedUnaryOperator` and `UselessPostfixExpression`: an operator whose result goes nowhere.

use super::TreeCheck;
use super::discard::is_discarded;
use super::names::FileNames;
use super::node::{code, first, last, name_of, operator, statements, unwrapped};
use super::scope::resolve;
use super::types::{self, NUMBERS};
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

pub(super) struct UnusedUnaryOperator;

pub(super) struct UselessPostfixExpression;

/// Whether `node` is a statement whose value nothing takes, as far as detekt looks: in the body of a
/// function, a loop or an `if` statement, or before the last line of a lambda.
fn is_unused_statement(node: Psi<'_>) -> bool {
    let Some(block) = node.parent().filter(|parent| parent.kind() == Kind::Block) else {
        return false;
    };
    block.parent().is_some_and(|owner| match owner.kind() {
        Kind::Fun
        | Kind::ClassInitializer
        | Kind::SecondaryConstructor
        | Kind::PropertyAccessor
        | Kind::Body => true,
        Kind::Then | Kind::Else => owner.parent().is_some_and(is_discarded),
        Kind::FunctionLiteral => statements(block).last() != Some(node),
        _ => false,
    })
}

/// The `+x` or `-x` a statement starts with.
fn leading_sign(statement: Psi<'_>) -> Option<Psi<'_>> {
    let mut node = statement;
    while node.kind() == Kind::BinaryExpression {
        let is_arithmetic = matches!(
            operator(node),
            Some(Kind::Plus | Kind::Minus | Kind::Mul | Kind::Div | Kind::Perc)
        );
        node = first(node).filter(|_| is_arithmetic)?;
    }
    let is_sign = node.kind() == Kind::PrefixExpression
        && matches!(operator(node), Some(Kind::Plus | Kind::Minus));
    is_sign.then_some(node)
}

fn is_number<'t>(names: &FileNames<'t>, operand: Psi<'t>) -> bool {
    let node = unwrapped(operand);
    if node.kind() == Kind::BinaryExpression {
        return code(node)
            .filter(|child| child.kind() != Kind::OperationReference)
            .all(|side| is_number(names, side));
    }
    types::inferred(names, node)
        .is_some_and(|found| !found.is_nullable && NUMBERS.contains(&found.name))
}

impl TreeCheck for UnusedUnaryOperator {
    const NAME: &'static str = "UnusedUnaryOperator";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for block in tree.all(Kind::Block) {
            for statement in statements(block) {
                let Some(sign) = leading_sign(statement) else {
                    continue;
                };
                if !is_unused_statement(statement) {
                    continue;
                }
                let names = names.get_or_insert_with(|| FileNames::read(tree));
                // A file with its own sign operators may mean them for their effect
                let has_own = ["unaryPlus", "unaryMinus"]
                    .iter()
                    .any(|name| names.functions.contains_key(name));
                if !has_own && last(sign).is_some_and(|operand| is_number(names, operand)) {
                    report.report_at(
                        statement.start(),
                        format!("This '{}' is not used", statement.text()),
                    );
                }
            }
        }
    }
}

/// The expression around `node` once parentheses are passed, with the node that stands in it.
fn holder(node: Psi<'_>) -> Option<(Psi<'_>, Psi<'_>)> {
    let mut inner = node;
    let mut outer = node.parent()?;
    while outer.kind() == Kind::Parenthesized {
        inner = outer;
        outer = outer.parent()?;
    }
    Some((outer, inner))
}

/// Whether `node` is the right side of an assignment to `target`.
fn is_assigned_to(assignment: Psi<'_>, node: Psi<'_>, target: &str) -> bool {
    let is_assignment = assignment.kind() == Kind::BinaryExpression
        && matches!(
            operator(assignment),
            Some(
                Kind::Assign
                    | Kind::PlusEq
                    | Kind::MinusEq
                    | Kind::MulEq
                    | Kind::DivEq
                    | Kind::PercEq
            )
        );
    is_assignment
        && last(assignment) == Some(node)
        && first(assignment).is_some_and(|left| left.text() == target)
}

/// Whether the operand is a `var` declared in a block, which the `return` leaves for good.
fn is_local_variable(operand: Psi<'_>) -> bool {
    operand.kind() == Kind::ReferenceExpression
        && name_of(operand)
            .and_then(|name| resolve(operand, name))
            .is_some_and(|found| {
                found.child(Kind::VarKeyword).is_some() && found.is_in(Kind::Block)
            })
}

fn is_useless(node: Psi<'_>) -> bool {
    let (Some(operand), Some((outer, inner))) = (first(node), holder(node)) else {
        return false;
    };
    let target = operand.text();
    let is_returned = outer.kind() == Kind::Return && is_local_variable(operand);
    if is_assigned_to(outer, inner, target) || is_returned {
        return true;
    }
    // One operand of a sum or the like, which is itself assigned or returned
    if outer.kind() != Kind::BinaryExpression {
        return false;
    }
    holder(outer).is_some_and(|(above, sum)| {
        is_assigned_to(above, sum, target)
            || (above.kind() == Kind::Return && is_local_variable(operand))
    })
}

impl TreeCheck for UselessPostfixExpression {
    const NAME: &'static str = "UselessPostfixExpression";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        for node in tree.all(Kind::PostfixExpression) {
            let is_step = matches!(operator(node), Some(Kind::PlusPlus | Kind::MinusMinus));
            if is_step && is_useless(node) {
                report.report_at(
                    node.start(),
                    format!(
                        "The result of the postfix expression: {} will not be used and is therefore useless.",
                        node.text()
                    ),
                );
            }
        }
    }
}
