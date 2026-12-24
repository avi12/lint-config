//! `chain-wrapping`, `mixed-condition-operators` and `no-line-break-before-assignment`.

use crate::rules::Report;

use super::super::psi::{Kind, Psi, Tree};

/// The operators that belong at the start of a line.
const LEADING: [Kind; 3] = [Kind::Dot, Kind::SafeAccess, Kind::Elvis];

/// The operators that belong at the end of a line.
const TRAILING: [Kind; 7] = [
    Kind::Mul,
    Kind::Div,
    Kind::Perc,
    Kind::AndAnd,
    Kind::OrOr,
    Kind::Plus,
    Kind::Minus,
];

/// What a `*` spreads an array after: an opening, a separator, or any operator (a name can be one).
const BEFORE_SPREAD: [Kind; 40] = [
    Kind::LPar,
    Kind::Comma,
    Kind::LBrace,
    Kind::ElseKeyword,
    Kind::AsKeyword,
    Kind::AsSafe,
    Kind::IsKeyword,
    Kind::InKeyword,
    Kind::NotIn,
    Kind::NotIs,
    Kind::Identifier,
    Kind::Dot,
    Kind::SafeAccess,
    Kind::Elvis,
    Kind::PlusPlus,
    Kind::MinusMinus,
    Kind::ExclExcl,
    Kind::Excl,
    Kind::Mul,
    Kind::Plus,
    Kind::Minus,
    Kind::Div,
    Kind::Perc,
    Kind::OpenAngle,
    Kind::CloseAngle,
    Kind::LtEq,
    Kind::GtEq,
    Kind::EqEqEq,
    Kind::ExclEqEq,
    Kind::EqEq,
    Kind::ExclEq,
    Kind::AndAnd,
    Kind::OrOr,
    Kind::Range,
    Kind::RangeUntil,
    Kind::Assign,
    Kind::PlusEq,
    Kind::MinusEq,
    Kind::MulEq,
    Kind::DivEq,
];

/// The rule `chain-wrapping`.
pub(in super::super) fn check_operators(tree: &Tree, report: &mut Report<'_>) {
    for token in tree.nodes() {
        let kind = token.kind();
        if LEADING.contains(&kind) && ends_line(token) {
            report.report_at(
                token.start(),
                format!("Line must not end with \"{}\"", token.text()),
            );
        } else if TRAILING.contains(&kind) && token.starts_line() && is_infix(token) {
            report.report_at(
                token.start(),
                format!("Line must not begin with \"{}\"", token.text()),
            );
        }
    }
}

fn ends_line(token: Psi<'_>) -> bool {
    let is_elvis_before_comment = token.kind() == Kind::Elvis
        && token
            .next_leaf()
            .is_some_and(|leaf| leaf.is_inline_space() || leaf.kind().is_comment());
    let is_last = token.next_code_leaf().is_some_and(Psi::starts_line);
    is_last && !is_elvis_before_comment
}

fn is_infix(token: Psi<'_>) -> bool {
    match token.kind() {
        Kind::Plus | Kind::Minus => !token
            .parent()
            .is_some_and(|operator| operator.is_in(Kind::PrefixExpression)),
        Kind::Mul => !token
            .prev_code_leaf()
            .is_some_and(|before| BEFORE_SPREAD.contains(&before.kind())),
        _ => true,
    }
}

/// The rule `no-line-break-before-assignment`.
pub(in super::super) fn check_assignments(tree: &Tree, report: &mut Report<'_>) {
    for assign in tree.all(Kind::Assign) {
        if let Some(space) = assign.prev().filter(|space| space.is_newline_space()) {
            report.report_at(space.start(), "Line break before assignment is not allowed");
        }
    }
}

/// The logical operators on the way down to an expression.
#[derive(Clone, Copy, Default)]
struct Seen {
    has_and: bool,
    has_or: bool,
}

/// The rule `mixed-condition-operators`.
pub(in super::super) fn check_mixed_conditions(tree: &Tree, report: &mut Report<'_>) {
    for root in tree.all(Kind::BinaryExpression) {
        if !root.is_in(Kind::BinaryExpression) && is_mixed(root, Seen::default()) {
            report.report_at(
                root.start(),
                "A condition with mixed usage of '&&' and '||' is hard to read. Use parenthesis to clarify the \
                 (sub)condition.",
            );
        }
    }
}

/// Whether an operand of the condition `node`, not in parentheses, uses the other logical operator.
fn is_mixed(node: Psi<'_>, above: Seen) -> bool {
    let operator = node
        .child(Kind::OperationReference)
        .and_then(Psi::first_child)
        .map(Psi::kind);
    let seen = Seen {
        has_and: above.has_and || operator == Some(Kind::AndAnd),
        has_or: above.has_or || operator == Some(Kind::OrOr),
    };
    let is_logical = matches!(operator, Some(Kind::AndAnd | Kind::OrOr));
    let is_mixed_here = is_logical && seen.has_and && seen.has_or;
    is_mixed_here
        || node
            .children()
            .filter(|child| child.kind() == Kind::BinaryExpression)
            .any(|child| is_mixed(child, seen))
}
