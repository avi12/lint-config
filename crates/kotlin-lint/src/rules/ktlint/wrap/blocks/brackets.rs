//! `wrapping`: parentheses and brackets around content that goes over several lines, and the end of a raw string.

use crate::rules::Report;

use super::super::psi::{Kind, Psi};
use super::super::walk::{is_followed_by, is_multiline_template};
use super::{closing_of, report_missing_after, report_missing_before};

/// The arguments that may go over lines without a line break around them.
const LOOSE_ARGUMENTS: [Kind; 2] = [Kind::LambdaExpression, Kind::Fun];

/// The calls that take the indent off a raw string.
const TRIMS: [&str; 2] = ["trimIndent()", "trimMargin()"];

/// Whether an argument itself goes over lines, not only a lambda or function in it.
pub(super) fn has_line_break_in_argument(argument: Psi<'_>) -> bool {
    argument
        .children()
        .any(|child| child.has_newline() && !LOOSE_ARGUMENTS.contains(&child.kind()))
}

pub(super) fn check(opening: Psi<'_>, report: &mut Report<'_>) {
    let closing_kind = closing_of(opening.kind());
    let closing = opening
        .after()
        .find(|sibling| Some(sibling.kind()) == closing_kind);
    let Some(closing) = closing else {
        return;
    };
    if !opening.tree().has_newline(opening.end(), closing.start()) {
        return;
    }
    let content = || {
        opening
            .after()
            .take_while(|sibling| sibling.start() < closing.start())
    };
    let is_multiline = content().any(|sibling| {
        if sibling.kind() == Kind::ValueArgument {
            has_line_break_in_argument(sibling)
        } else {
            sibling.has_newline()
        }
    });
    let mut arguments = content().filter(|sibling| sibling.kind() == Kind::ValueArgument);
    let first_argument = arguments.next();
    let has_one_argument = first_argument.is_some() && arguments.next().is_none();
    let is_block_argument = first_argument
        .and_then(Psi::first_child)
        .is_some_and(|value| matches!(value.kind(), Kind::ObjectLiteral | Kind::LambdaExpression));
    let is_hugging = has_one_argument && is_block_argument;
    if !is_multiline || is_hugging || is_unbroken_loop_header(opening) {
        return;
    }
    let is_condition = opening
        .next()
        .is_some_and(|next| next.kind() == Kind::Condition);
    if !is_condition && !has_break_before_content(opening) {
        report_missing_after(opening, report);
    }
    if !closing.starts_line() {
        report_missing_before(closing, report);
    }
}

fn has_break_before_content(opening: Psi<'_>) -> bool {
    opening
        .next_code_leaf()
        .and_then(|code| {
            code.leaves_before()
                .find(|leaf| !leaf.kind().is_comment() && !leaf.is_inline_space())
        })
        .is_some_and(Psi::is_newline_space)
}

/// Whether the parentheses are those of a `for` whose only line breaks are inside its parts.
fn is_unbroken_loop_header(opening: Psi<'_>) -> bool {
    let is_loop = opening.is_in(Kind::For);
    is_loop
        && !opening
            .after()
            .take_while(|sibling| sibling.kind() != Kind::RPar)
            .any(Psi::is_newline_space)
}

pub(super) fn check_closing_quote(quote: Psi<'_>, report: &mut Report<'_>) {
    let Some(template) = quote.parent() else {
        return;
    };
    let is_alone = quote
        .prev()
        .is_none_or(|before| before.text().trim().is_empty());
    let must_be_alone = is_multiline_template(template) && is_followed_by(template, &TRIMS);
    if must_be_alone && !is_alone {
        report.report_at(quote.start(), "Missing newline before \"\"\"");
    }
}
