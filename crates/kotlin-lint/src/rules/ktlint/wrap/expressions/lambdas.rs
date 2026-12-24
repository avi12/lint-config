//! `function-literal`: the parameters, the arrow and the body of a lambda.

use crate::rules::Report;

use super::super::lines::{Line, utf16_length};
use super::super::psi::{Kind, Psi, Tree};

/// What stands around the parameters on the line of the brace: a space before, and ` ->` after.
const AROUND_PARAMETERS: usize = 4;

/// The rule `function-literal`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let max_line_length = report.config().max_line_length();
    for literal in tree.all(Kind::FunctionLiteral) {
        let edges = literal.child(Kind::LBrace).zip(literal.child(Kind::RBrace));
        let Some((lbrace, rbrace)) = edges else {
            continue;
        };
        let lambda = Lambda {
            literal,
            lbrace,
            rbrace,
            arrow: literal.child(Kind::Arrow),
            body: literal.child(Kind::Block),
            max_line_length,
        };
        let are_edges_checked = lambda.check_parameters(report);
        lambda.check_arrow(report);
        if !are_edges_checked {
            lambda.check_body(report);
        }
    }
}

/// The parts of a lambda.
struct Lambda<'t> {
    literal: Psi<'t>,
    lbrace: Psi<'t>,
    rbrace: Psi<'t>,
    arrow: Option<Psi<'t>>,
    body: Option<Psi<'t>>,
    max_line_length: usize,
}

impl Lambda<'_> {
    /// Checks the parameters; whether that covered the space after the arrow and before the closing brace.
    fn check_parameters(&self, report: &mut Report<'_>) -> bool {
        let Some(list) = self.literal.child(Kind::ValueParameterList) else {
            // The empty list of `{ -> }` stands right before the arrow
            if let Some(arrow) = self.arrow {
                check_inline_parameters(arrow, arrow.start(), report);
            }
            return false;
        };
        let has_several = list
            .children()
            .filter(|child| child.kind() == Kind::ValueParameter)
            .nth(1)
            .is_some();
        let is_multiline = list.has_newline();
        let may_be_spread = has_several || self.is_first_parameter_too_far(list);
        if may_be_spread && (is_multiline || self.are_parameters_too_far(list)) {
            self.check_spread_parameters(list, report);
            return true;
        }
        if !is_multiline {
            check_inline_parameters(list, list.end(), report);
        }
        false
    }

    fn are_parameters_too_far(&self, list: Psi<'_>) -> bool {
        let before = Line::around(self.lbrace).until(self.lbrace.end()).length();
        let parameters: usize = list
            .leaves_from()
            .take_while(|leaf| leaf.start() < list.end())
            .map(|leaf| {
                if leaf.is_space() {
                    1
                } else {
                    utf16_length(leaf.text())
                }
            })
            .sum();
        before + parameters + AROUND_PARAMETERS > self.max_line_length
    }

    /// Whether the line is too long up to what follows the first parameter of a trailing lambda.
    fn is_first_parameter_too_far(&self, list: Psi<'_>) -> bool {
        let is_trailing = self
            .literal
            .parent()
            .is_some_and(|lambda| lambda.is_in(Kind::LambdaArgument));
        let after_first = list
            .child(Kind::ValueParameter)
            .filter(|_| is_trailing)
            .and_then(|parameter| {
                parameter
                    .leaves_after()
                    .find(|leaf| !leaf.is_inline_space() && !leaf.kind().is_comment())
            });
        after_first.is_some_and(|leaf| {
            Line::around(list).until(leaf.end()).length() > self.max_line_length
        })
    }

    fn check_spread_parameters(&self, list: Psi<'_>, report: &mut Report<'_>) {
        for parameter in list.children() {
            if parameter.kind() == Kind::ValueParameter && is_after_space(parameter) {
                report.report_at(parameter.start(), "Newline expected before parameter");
            }
        }
        if let Some(arrow) = self.arrow {
            if is_after_space(arrow) {
                report.report_at(arrow.start(), "Newline expected before arrow");
            }
            check_after_arrow(arrow, report);
        }
        self.check_before_rbrace(report);
    }

    fn check_before_rbrace(&self, report: &mut Report<'_>) {
        if is_after_space(self.rbrace) {
            report.report_at(self.rbrace.start(), "Newline expected before closing brace");
        }
    }

    fn check_arrow(&self, report: &mut Report<'_>) {
        let has_parameters = self.literal.child(Kind::ValueParameterList).is_some();
        let is_redundant = !has_parameters && self.body.is_some();
        let Some(arrow) = self.arrow.filter(|_| is_redundant) else {
            return;
        };
        let is_branch = self
            .literal
            .parent()
            .and_then(Psi::parent)
            .is_some_and(|parent| {
                matches!(parent.kind(), Kind::WhenEntry | Kind::Then | Kind::Else)
            });
        if !is_branch {
            report.report_at(
                arrow.start(),
                "Arrow is redundant when parameter list is empty",
            );
        }
    }

    fn check_body(&self, report: &mut Report<'_>) {
        let opening = self.arrow.unwrap_or(self.lbrace);
        let is_multiline = self.body.is_some_and(Psi::has_newline);
        let line = Line::around(self.body.unwrap_or(opening));
        if !is_multiline && line.length() <= self.max_line_length {
            return;
        }
        if self.arrow.is_some() {
            check_after_arrow(opening, report);
        } else if !opening.ends_line() {
            report.report_at(opening.start(), "Newline expected after opening brace");
        }
        self.check_before_rbrace(report);
    }
}

fn is_after_space(node: Psi<'_>) -> bool {
    node.prev_leaf().is_some_and(Psi::is_inline_space)
}

fn check_after_arrow(arrow: Psi<'_>, report: &mut Report<'_>) {
    if arrow.next_leaf().is_some_and(Psi::is_inline_space) {
        report.report_at(arrow.end() - 1, "Newline expected after arrow");
    }
}

/// Parameters that fit on one line stand between the brace and the arrow without line breaks. They start `node` and stop
/// at `end`.
fn check_inline_parameters(node: Psi<'_>, end: usize, report: &mut Report<'_>) {
    let is_after_comment = node.before().any(|sibling| sibling.kind().is_comment());
    if !is_after_comment && node.before().any(Psi::is_newline_space) {
        report.report_at(node.start(), "No newline expected before parameter");
    }
    let space = node.after().find(|sibling| sibling.is_space());
    if space.is_some_and(Psi::has_newline) {
        report.report_at(end, "No newline expected after parameter");
    }
}
