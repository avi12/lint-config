//! `binary-expression-wrapping`: where to break a line that an operator makes too long.

use crate::rules::Report;

use super::super::lines::Line;
use super::super::walk::{descend, is_part_of};
use crate::rules::psi::{Kind, Psi, Tree};

/// The way from a call to its lambda.
pub(super) const TO_LAMBDA: [Kind; 3] = [
    Kind::LambdaArgument,
    Kind::LambdaExpression,
    Kind::FunctionLiteral,
];

/// The rule `binary-expression-wrapping`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let max_line_length = report.config().max_line_length();
    for node in tree.all(Kind::BinaryExpression) {
        check_value(node, max_line_length, report);
        check_argument(node, max_line_length, report);
        check_leading_call(node, max_line_length, report);
        let is_too_long = node
            .last_child()
            .is_some_and(|last| ends_too_far(last, max_line_length))
            || is_in_long_condition(node, max_line_length);
        if is_too_long && let Some(operator) = node.child(Kind::OperationReference) {
            check_operator(operator, report);
        }
    }
}

/// Whether the line `node` starts on is too long up to the end of `node`.
fn ends_too_far(node: Psi<'_>, max_line_length: usize) -> bool {
    Line::around(node).until(node.end()).length() > max_line_length
}

/// The value of a property or function on the line of its `=`.
fn check_value(node: Psi<'_>, max_line_length: usize, report: &mut Report<'_>) {
    if !node.is_in(Kind::Property) && !node.is_in(Kind::Fun) {
        return;
    }
    let is_on_line_of_assignment = node
        .before()
        .find(|sibling| sibling.kind() == Kind::Assign)
        .is_some_and(|assign| !assign.has_newline_to(node.first_leaf()));
    if is_on_line_of_assignment && Line::around(node).length() > max_line_length {
        report.report_at(
            node.start(),
            "Line is exceeding max line length. Break line between assignment and expression",
        );
    }
}

fn check_argument(node: Psi<'_>, max_line_length: usize, report: &mut Report<'_>) {
    let is_argument = node.is_in(Kind::ValueArgument) && !node.starts_line();
    if is_argument && ends_too_far(node, max_line_length) {
        report.report_at(
            node.start(),
            "Line is exceeding max line length. Break line before expression",
        );
    }
}

/// A call with a lambda as the first operand.
fn check_leading_call(node: Psi<'_>, max_line_length: usize, report: &mut Report<'_>) {
    let literal = node
        .children()
        .find(|child| !child.is_leaf() || !child.is_code())
        .filter(|child| child.kind() == Kind::CallExpression)
        .filter(|call| ends_too_far(*call, max_line_length))
        .and_then(|call| descend(call, &TO_LAMBDA));
    let Some(literal) = literal else {
        return;
    };
    if let Some(lbrace) = literal.child(Kind::LBrace) {
        report.report_at(lbrace.start() + 1, "Newline expected after '{'");
    }
    if let Some(rbrace) = literal.child(Kind::RBrace) {
        report.report_at(rbrace.start(), "Newline expected before '}'");
    }
}

fn is_in_long_condition(node: Psi<'_>, max_line_length: usize) -> bool {
    node.parent()
        .filter(|parent| parent.kind() == Kind::Condition)
        .and_then(|condition| {
            condition
                .leaves_after()
                .find(|leaf| leaf.is_newline_space())
        })
        .and_then(Psi::prev_leaf)
        .is_some_and(|last| ends_too_far(last, max_line_length))
}

fn check_operator(operator: Psi<'_>, report: &mut Report<'_>) {
    let Some(next) = operator.next().filter(|next| !next.is_newline_space()) else {
        return;
    };
    if is_part_of(operator, Kind::LongStringTemplateEntry) {
        return;
    }
    let is_elvis = operator
        .first_child()
        .is_some_and(|token| token.kind() == Kind::Elvis);
    if !is_elvis {
        report.report_at(
            next.start(),
            format!(
                "Line is exceeding max line length. Break line after '{}' in binary expression",
                operator.text()
            ),
        );
        return;
    }
    let space = operator.leaves_before().find(|leaf| leaf.is_space());
    if space.is_some_and(|space| !space.has_newline()) {
        report.report_at(
            operator.start(),
            "Line is exceeding max line length. Break line before '?:'",
        );
    }
}
