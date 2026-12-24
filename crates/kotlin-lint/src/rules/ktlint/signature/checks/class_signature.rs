//! `class-signature`: constructor parameters take a line each, and supertypes stand where the header leaves room.
//!
//! The official code style breaks the parameters over lines from the first one on, so a list that has any never takes
//! one line only.

use super::super::Scope;
use super::super::model::{Class, Kind, Model, ParamList, Part, Supertype, width_of};
use super::first_modifier;

pub(super) fn check(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    for class in &model.classes {
        let has_line_comment = class.list.as_ref().is_some_and(|list| {
            list.range.clone().any(|index| {
                let is_in_param = list.params.iter().any(|param| param.range.contains(&index));
                !is_in_param && model.leaves.kind(index) == Some(Kind::LineComment)
            })
        });
        let has_params = class
            .list
            .as_ref()
            .is_some_and(|list| !list.params.is_empty());
        let is_wrapped = has_params
            || has_line_comment
            || header_length(model, class, class.colon) > scope.layout.max_line_length;
        check_constructor(scope, class);
        check_supertypes(scope, class, is_wrapped);
        let is_spaced = class
            .body
            .is_none_or(|open| model.leaves.text(open - 1) == " ");
        if let Some(open) = class.body.filter(|_| !is_spaced) {
            scope.flag(open, "Expected a single space before class body");
        }
    }
}

/// How long the line of the header would be up to `last`, or up to its body when there is no `last`.
fn header_length(model: &Model, class: &Class, last: Option<usize>) -> usize {
    let leaves = &model.leaves;
    let indent = width_of(leaves.indent_of(class.range.start));
    let mut first = first_modifier(model, class.keyword);
    if let Some((mut start, None)) = first {
        // a line comment does not start the header, any other does
        while leaves.kind(start) == Some(Kind::LineComment) {
            start = leaves.code_at(start);
        }
        first = Some((start, None));
    }
    // ktlint never finds a context as the start of the header, and counts nothing
    if matches!(first, Some((_, Some(Part::Context)))) {
        return indent;
    }
    let start = first.map_or(class.keyword, |(start, _)| start);
    let end = last.or(class.body).map_or(class.range.end, |last| last + 1);
    let needless = needless_list(model, class)
        .map_or(0, |list| leaves.width(list.range.start, list.range.end));
    (indent + leaves.width(start, end)).saturating_sub(needless)
}

/// The empty `()` of the class when nothing asks for it.
fn needless_list<'a>(model: &Model, class: &'a Class) -> Option<&'a ParamList> {
    let leaves = &model.leaves;
    let list = class.list.as_ref().filter(|list| list.params.is_empty())?;
    let is_expected = model
        .modifiers_before(class.keyword)
        .is_some_and(|modifiers| modifiers.has_word(leaves, "expect"));
    let has_comment = list.range.clone().any(|index| leaves.is_comment(index));
    let has_secondary = class.body.is_some_and(|open| {
        let close = leaves.partner(open).unwrap_or(open);
        (open..close).any(|index| {
            leaves.is_text(index, "constructor")
                && leaves.outer(index) == Some(open)
                && leaves.is_text(leaves.next_code(index), "(")
        })
    });
    let is_needed = is_expected || has_comment || class.has_constructor_word || has_secondary;
    (!is_needed).then_some(list)
}

fn check_constructor(scope: &mut Scope<'_, '_>, class: &Class) {
    let model = scope.model;
    if let Some(list) = needless_list(model, class) {
        scope.flag(list.range.start, "No parenthesis expected");
    }
    let Some(list) = class.list.as_ref().filter(|list| !list.params.is_empty()) else {
        return;
    };
    for (index, param) in list.params.iter().enumerate() {
        if model.leaves.is_first_on_line(param.range.start) {
            continue;
        }
        let message = if index == 0 {
            "Newline expected after opening parenthesis"
        } else {
            "Parameter should start on a newline"
        };
        scope.flag(param.range.start, message);
    }
    let close = list.range.end - 1;
    if !model.leaves.is_first_on_line(close) {
        scope.flag(close, "Newline expected before closing parenthesis");
    }
}

fn check_supertypes(scope: &mut Scope<'_, '_>, class: &Class, is_wrapped: bool) {
    let Some(first) = class.supertypes.first() else {
        return;
    };
    let call = class
        .supertypes
        .iter()
        .find(|entry| entry.arguments.is_some());
    if let Some(call) = call.filter(|_| first.arguments.is_none()) {
        scope.flag(call.range.start, "Super type call must be first super type");
    }
    match (class.supertypes.len(), is_wrapped) {
        (1, true) => check_after_wrapped(scope, first),
        (1, false) => check_only_supertype(scope, class, first),
        _ => check_many_supertypes(scope, class),
    }
    for gap in class.supertypes.iter().filter_map(|entry| entry.gap) {
        scope.flag(gap, "No whitespace expected");
    }
}

/// The only supertype of a class whose parameters are broken over lines stays on the line of the `)`.
fn check_after_wrapped(scope: &mut Scope<'_, '_>, first: &Supertype) {
    let leaves = &scope.model.leaves;
    let start = first.range.start;
    let is_after_line_comment = start >= 2 && leaves.kind(start - 2) == Some(Kind::LineComment);
    if leaves.is_first_on_line(start) && !is_after_line_comment {
        scope.flag(start, "Expected single space before the super type");
    }
}

fn check_only_supertype(scope: &mut Scope<'_, '_>, class: &Class, first: &Supertype) {
    let model = scope.model;
    let leaves = &model.leaves;
    let start = first.range.start;
    let is_long = leaves.spans_lines(start, first.range.end)
        || header_length(model, class, None) > scope.layout.max_line_length;
    if is_long {
        if !leaves.is_first_on_line(start) {
            scope.flag(start, "Super type should start on a newline");
        }
        return;
    }
    if !is_after_one_space(scope, start) {
        scope.flag(start, "Expected single space before the super type");
    }
}

fn is_after_one_space(scope: &Scope<'_, '_>, index: usize) -> bool {
    let leaves = &scope.model.leaves;
    leaves
        .white_before(index)
        .is_some_and(|white| leaves.text(white) == " ")
}

fn check_many_supertypes(scope: &mut Scope<'_, '_>, class: &Class) {
    let leaves = &scope.model.leaves;
    let has_broken_list = class.list.as_ref().is_some_and(|list| {
        let last = (list.range.start..list.range.end - 1)
            .rev()
            .find(|&index| !leaves.is_comment(index));
        last.is_some_and(|last| leaves.is_line_break(last))
    });
    for (index, entry) in class.supertypes.iter().enumerate() {
        let start = entry.range.start;
        if index > 0 || !has_broken_list {
            if !leaves.is_first_on_line(start) {
                scope.flag(start, "Super type should start on a newline");
            }
            continue;
        }
        let is_after_line_comment = leaves
            .white_before(start)
            .and_then(|white| white.checked_sub(1))
            .is_some_and(|before| leaves.kind(before) == Some(Kind::LineComment));
        if !is_after_line_comment && !is_after_one_space(scope, start) {
            scope.flag(start, "Expected single space before the first super type");
        }
    }
}
