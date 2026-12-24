//! `chain-method-continuation`: the calls of a chain all on one line, or each on its own.

use crate::rules::Report;

use super::super::lines::Line;
use super::super::psi::{Kind, Psi, Tree};
use super::super::walk::{descend, is_multiline_template, limit};
use super::binary::TO_LAMBDA;

/// From how many calls on a chain has to go over lines.
const FORCE_FROM_KEY: &str =
    "ktlint_chain_method_rule_force_multiline_when_chain_operator_count_greater_or_equal_than";
const DEFAULT_FORCE_FROM: usize = 4;

/// What a link of a chain can be.
const LINKS: [Kind; 6] = [
    Kind::ArrayAccessExpression,
    Kind::CallExpression,
    Kind::DotQualifiedExpression,
    Kind::PostfixExpression,
    Kind::PrefixExpression,
    Kind::SafeAccessExpression,
];

/// Around what a chain is left alone.
const IGNORED_PARENTS: [Kind; 3] = [
    Kind::ImportDirective,
    Kind::PackageDirective,
    Kind::LongStringTemplateEntry,
];

/// What can end a call, a string or an index.
const CLOSING: [Kind; 4] = [Kind::ClosingQuote, Kind::RBrace, Kind::RBracket, Kind::RPar];

/// The limits of the rule.
#[derive(Clone, Copy)]
struct Limits {
    line_length: usize,
    force_from: usize,
}

/// Where line breaks stand in a chain.
#[derive(Clone, Copy, Default)]
struct Breaks {
    is_before_first: bool,
    is_between: bool,
    is_after_last: bool,
}

impl Breaks {
    const fn has_any(self) -> bool {
        self.is_before_first || self.is_between || self.is_after_last
    }
}

/// A chain: its outermost expression with a dot, and its dots in order.
struct Chain<'t> {
    root: Psi<'t>,
    operators: Vec<Psi<'t>>,
    breaks: Breaks,
}

/// The rule `chain-method-continuation`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let limits = Limits {
        line_length: report.config().max_line_length(),
        force_from: limit(report.config(), FORCE_FROM_KEY, DEFAULT_FORCE_FROM),
    };
    for node in tree.nodes().filter(|node| LINKS.contains(&node.kind())) {
        let is_outermost = node
            .parent()
            .is_none_or(|parent| !LINKS.contains(&parent.kind()));
        if !is_outermost {
            continue;
        }
        let mut operators = Vec::new();
        let Some((root, breaks)) = collect(node, &mut operators) else {
            continue;
        };
        let is_ignored = root
            .parent()
            .is_some_and(|parent| IGNORED_PARENTS.contains(&parent.kind()));
        if !is_ignored {
            let chain = Chain {
                root,
                operators,
                breaks,
            };
            chain.check(limits, report);
        }
    }
}

/// Adds the dots of the chain that ends in `node` to `operators`, in order, and gives the outermost expression with a
/// dot; `None` when there is none.
fn collect<'t>(node: Psi<'t>, operators: &mut Vec<Psi<'t>>) -> Option<(Psi<'t>, Breaks)> {
    if !LINKS.contains(&node.kind()) {
        return None;
    }
    if is_dotted(node) {
        return Some(node).zip(collect_dotted(node, operators));
    }
    let mut chains = node
        .children()
        .filter_map(|child| collect(child, operators));
    let only = chains.next()?;
    chains.next().is_none().then_some(only)
}

fn is_dotted(node: Psi<'_>) -> bool {
    matches!(
        node.kind(),
        Kind::DotQualifiedExpression | Kind::SafeAccessExpression
    )
}

fn collect_breaks<'t>(node: Psi<'t>, operators: &mut Vec<Psi<'t>>) -> Breaks {
    collect(node, operators).map_or_else(Breaks::default, |(_, breaks)| breaks)
}

fn collect_dotted<'t>(node: Psi<'t>, operators: &mut Vec<Psi<'t>>) -> Option<Breaks> {
    let from = operators.len();
    let operator = node
        .children()
        .find(|child| matches!(child.kind(), Kind::Dot | Kind::SafeAccess))?;
    let left = operator.prev_code()?;
    let right = operator.next_code()?;
    let before = collect_breaks(left, operators);
    operators.push(operator);
    let after = collect_breaks(right, operators);
    let is_after_break = |dot: Psi<'_>| dot.before().any(Psi::is_newline_space);
    let has_break_after = operator.after().any(Psi::is_newline_space);
    let mut breaks = Breaks {
        is_before_first: before.is_before_first,
        is_between: before.is_between || before.is_after_last || is_after_break(operator),
        is_after_last: right.has_newline() || has_break_after || after.has_any(),
    };
    match operators.get(from..).unwrap_or_default() {
        [_] => {
            breaks.is_before_first = left.has_newline() || is_after_break(operator);
            breaks.is_between = false;
        }
        [first, _] => breaks.is_between |= is_after_break(*first),
        _ => {}
    }
    Some(breaks)
}

impl Chain<'_> {
    fn check(&self, limits: Limits, report: &mut Report<'_>) {
        let must_break = self.breaks.is_between
            || self.is_forced(limits.force_from)
            || self.is_too_long(limits.line_length);
        for operator in &self.operators {
            if !is_java_class(*operator) && !is_reference(*operator) {
                check_break_before(*operator, must_break, report);
            }
            check_after(*operator, report);
        }
    }

    /// Whether the chain, without line breaks, has too many calls for one line.
    fn is_forced(&self, force_from: usize) -> bool {
        let is_on_string = self
            .operators
            .first()
            .and_then(|operator| operator.prev_code())
            .is_some_and(|receiver| receiver.kind() == Kind::StringTemplate);
        let is_on_one_line = !self.breaks.is_before_first && !self.breaks.is_after_last;
        is_on_one_line && !is_on_string && self.operators.len() >= force_from
    }

    /// Whether the line of the chain is too long, not counting the lambda of the last call.
    fn is_too_long(&self, max_line_length: usize) -> bool {
        if self.root.is_in(Kind::BinaryExpression) {
            return false;
        }
        let lambda = self
            .operators
            .last()
            .and_then(|operator| operator.next_code())
            .filter(|call| call.kind() == Kind::CallExpression)
            .and_then(|call| descend(call, &TO_LAMBDA));
        let end = lambda.map_or(self.root.end(), Psi::start);
        Line::around(self.root).until(end).length() > max_line_length
    }
}

/// Whether the dot is the one in `Type::class.java`.
fn is_java_class(operator: Psi<'_>) -> bool {
    let is_after_class = operator
        .prev_code()
        .is_some_and(|before| before.kind() == Kind::ClassLiteralExpression);
    let is_before_java = operator.next_code().is_some_and(|after| {
        after.kind() == Kind::ReferenceExpression && after.first_leaf().text() == "java"
    });
    is_after_class && is_before_java && operator.is_in(Kind::DotQualifiedExpression)
}

/// Whether the dot joins plain names: `a.b.c`.
fn is_reference(operator: Psi<'_>) -> bool {
    let is_name =
        |node: Option<Psi<'_>>| node.is_some_and(|node| node.kind() == Kind::ReferenceExpression);
    let Some(parent) = operator.parent() else {
        return false;
    };
    let left = parent.first_child();
    let is_left_reference = is_name(left) || is_name(left.and_then(Psi::last_child));
    let is_plain_dot = parent.kind() == Kind::DotQualifiedExpression;
    is_plain_dot && is_left_reference && is_name(parent.last_child())
}

fn check_break_before(operator: Psi<'_>, must_break: bool, report: &mut Report<'_>) {
    if follows_multiline_call(operator) {
        if operator.starts_line() {
            report.report_at(
                operator.start(),
                format!("Unexpected newline before '{}'", operator.text()),
            );
        }
        return;
    }
    let has_comment = || {
        operator
            .parent()
            .is_some_and(|parent| parent.children().any(|child| child.kind().is_comment()))
    };
    if !operator.starts_line() && (must_break || has_comment()) {
        report.report_at(
            operator.start(),
            format!("Expected newline before '{}'", operator.text()),
        );
    }
}

fn check_after(operator: Psi<'_>, report: &mut Report<'_>) {
    let comment = operator
        .after()
        .find(|sibling| !sibling.is_space())
        .filter(|sibling| sibling.kind().is_comment());
    if let Some(comment) = comment {
        report.report_at(
            comment.start(),
            "No comment expected at this location in method chain",
        );
    }
    if operator.ends_line() {
        report.report_at(
            operator.end() - 1,
            format!("Unexpected newline after '{}'", operator.text()),
        );
    }
}

/// Whether the dot comes after a bracket that starts a line, or after a raw string over several lines.
fn follows_multiline_call(operator: Psi<'_>) -> bool {
    let closing = operator
        .leaves_before()
        .find(|leaf| !leaf.is_space())
        .filter(|leaf| CLOSING.contains(&leaf.kind()));
    let Some(closing) = closing else {
        return false;
    };
    let ends_raw_string =
        closing.kind() == Kind::ClosingQuote && closing.parent().is_some_and(is_multiline_template);
    closing.starts_line() || ends_raw_string
}
