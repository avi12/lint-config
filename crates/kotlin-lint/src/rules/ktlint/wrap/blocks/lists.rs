//! `wrapping`: super types, parameters, arguments and types that go over several lines.

use crate::rules::Report;

use super::brackets::has_line_break_in_argument;
use super::{report_missing_after, report_missing_before_at};
use crate::rules::psi::{Kind, Psi};

/// The kinds of the entries of a super type list.
const SUPER_TYPES: [Kind; 3] = [
    Kind::SuperTypeEntry,
    Kind::SuperTypeCallEntry,
    Kind::DelegatedSuperTypeEntry,
];

pub(super) fn check_super_types(list: Psi<'_>, report: &mut Report<'_>) {
    if !list.has_newline() || !needs_separate_lines(list) {
        return;
    }
    if !list.starts_line()
        && let Some(colon) = list.prev_code_leaf()
    {
        let is_after_wrapped_list = colon
            .prev_code_leaf()
            .is_some_and(|leaf| leaf.kind() == Kind::RPar && leaf.starts_line());
        if !colon.starts_line() && !is_after_wrapped_list {
            report_missing_after(colon, report);
        }
    }
    for comma in list.children().filter(|child| child.kind() == Kind::Comma) {
        let is_last_on_line = comma.next().is_some_and(Psi::is_newline_space);
        let is_before_comment = comma
            .leaves_after()
            .find(|leaf| !leaf.is_inline_space())
            .is_some_and(|leaf| leaf.kind().is_comment());
        if !is_last_on_line && !is_before_comment {
            report_missing_after(comma, report);
        }
    }
}

/// Whether there are several super types and not only the last one is a class that is constructed.
fn needs_separate_lines(list: Psi<'_>) -> bool {
    let mut kinds = list
        .children()
        .map(Psi::kind)
        .filter(|kind| SUPER_TYPES.contains(kind))
        .peekable();
    let Some(mut current) = kinds.next() else {
        return false;
    };
    if kinds.peek().is_none() {
        return false;
    }
    let mut are_others_interfaces = true;
    for kind in kinds {
        are_others_interfaces &= current == Kind::SuperTypeEntry;
        current = kind;
    }
    !(are_others_interfaces && current == Kind::SuperTypeCallEntry)
}

pub(super) fn check_values(list: Psi<'_>, report: &mut Report<'_>) {
    if !list.has_newline() {
        return;
    }
    // The comma between two values that go over lines is reported once
    let mut last_comma = None;
    for child in list.children() {
        let is_multiline = match child.kind() {
            Kind::ValueArgument => has_line_break_in_argument(child),
            Kind::ValueParameter | Kind::Annotation => child.has_newline(),
            _ => false,
        };
        if is_multiline {
            for comma in commas_without_break(child).into_iter().flatten() {
                if last_comma.replace(comma.start()) != Some(comma.start()) {
                    report_missing_after(comma, report);
                }
            }
        }
    }
}

/// The commas before and after `value` that need a line break after them but have none.
fn commas_without_break(value: Psi<'_>) -> [Option<Psi<'_>>; 2] {
    let is_comma = |sibling: &Psi<'_>| sibling.kind() == Kind::Comma;
    let is_line_end = |comma: Psi<'_>| comma.next().is_some_and(Psi::is_newline_space);
    let comma_before = value
        .before()
        .find(|sibling| !sibling.is_space())
        .filter(is_comma)
        .filter(|comma| !is_line_end(*comma));
    let comma_after = value
        .after()
        .find(|sibling| !sibling.is_space())
        .filter(is_comma)
        .filter(|comma| !is_line_end(*comma));
    let is_last_parameter = value.kind() == Kind::ValueParameter
        && !value
            .after()
            .any(|sibling| sibling.kind() == Kind::ValueParameter);
    let is_destructured = value
        .first_child()
        .is_some_and(|child| child.kind() == Kind::DestructuringDeclaration);
    let is_before_comment = |comma: &Psi<'_>| {
        comma
            .next()
            .and_then(Psi::next)
            .is_some_and(|sibling| sibling.kind().is_comment())
    };
    let is_exempt = is_last_parameter && is_destructured;
    [
        comma_before,
        comma_after.filter(|comma| !is_exempt && !is_before_comment(comma)),
    ]
}

pub(super) fn check_types(list: Psi<'_>, report: &mut Report<'_>) {
    if !list.has_newline() {
        return;
    }
    let before = |node: Psi<'_>| {
        node.before()
            .find(|sibling| !sibling.kind().is_comment())
            .map(|sibling| {
                (
                    sibling.kind() == Kind::OpenAngle,
                    sibling.is_space(),
                    sibling.has_newline(),
                )
            })
    };
    for child in list.children() {
        let is_type = matches!(child.kind(), Kind::TypeProjection | Kind::TypeParameter);
        if is_type && matches!(before(child), Some((true, ..) | (_, true, false))) {
            report_missing_before_at(child, report);
        }
    }
    if let Some(closing) = list.child(Kind::CloseAngle)
        && !matches!(before(closing), Some((_, true, true)))
    {
        report_missing_before_at(closing, report);
    }
}
