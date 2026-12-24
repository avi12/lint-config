//! `parameter-list-wrapping`: a parameter list that takes more than one line gives each parameter its own.

use super::super::Scope;
use super::super::model::{Kind, Leaves, Model, Owner, ParamList, width_of};

/// Words before a `(` that is no argument list of a call.
const NOT_CALLED: [&str; 7] = ["if", "while", "for", "when", "catch", "return", "in"];

/// Brackets a called expression may end with.
const CALLEE_ENDS: [&str; 4] = [")", ">", "]", "}"];

pub(super) fn check(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    for list in &model.lists {
        if list.owner == Owner::FunctionType {
            check_nullable_type(scope, list);
        }
        if list.owner.has_list() {
            check_list(scope, list);
        }
    }
}

fn check_list(scope: &mut Scope<'_, '_>, list: &ParamList) {
    let leaves = &scope.model.leaves;
    let start = list.range.start;
    if is_after_comment(leaves, start) {
        scope.flag(start, "Parameter list should not be preceded by a comment");
        return;
    }
    if !needs_wrapping(scope.model, list, scope.layout.max_line_length) {
        return;
    }
    if list.owner == Owner::Declaration && leaves.is_first_on_line(start) {
        scope.flag(start, "Unnecessary newline before \"(\"");
    }
    let closing = list
        .close
        .map(|close| (close, "Missing newline before \")\""));
    let places = list
        .params
        .iter()
        .map(|param| (param.range.start, "Parameter should start on a newline"))
        .chain(closing);
    for (index, message) in places {
        if !leaves.is_first_on_line(index) {
            scope.flag(index, message);
        }
    }
}

/// Whether the leaf before the one before the list is a comment, which is all ktlint looks at.
fn is_after_comment(leaves: &Leaves, start: usize) -> bool {
    let Some(last) = (0..start).rev().find(|&index| !leaves.is_white(index)) else {
        return false;
    };
    let is_doc = leaves.kind(last) == Some(Kind::Doc);
    is_doc || (last > 0 && leaves.is_comment(last - 1))
}

fn needs_wrapping(model: &Model, list: &ParamList, max: usize) -> bool {
    let leaves = &model.leaves;
    let start = list.range.start;
    if list.close == Some(start + 1) {
        return false;
    }
    if list.params.iter().any(|param| param.is_annotated) {
        return true;
    }
    if list.owner == Owner::Lambda && is_on_line_of_arguments(model, start) {
        return false;
    }
    leaves.spans_lines(start, list.range.end) || line_length(leaves, start) > max
}

/// Whether the lambda whose parameters start at `start` stands in or right after the arguments of a call, on the line
/// of the bracket or comma before it.
fn is_on_line_of_arguments(model: &Model, start: usize) -> bool {
    let leaves = &model.leaves;
    let brace = leaves.prev_code(start);
    let Some(mark) = brace.and_then(|brace| leaves.prev_code(brace)) else {
        return false;
    };
    let open = match leaves.text(mark) {
        ")" => leaves.partner(mark),
        "(" => Some(mark),
        "," => leaves.outer(mark).filter(|&open| leaves.is_text(open, "(")),
        _ => None,
    };
    let has_break = (mark + 1..start).any(|index| leaves.is_line_break(index));
    !has_break && open.is_some_and(|open| is_call(model, open))
}

/// Whether the `(` at `open` starts the arguments of a call expression, which those of a constructor call in a header are not.
fn is_call(model: &Model, open: usize) -> bool {
    let leaves = &model.leaves;
    let Some(callee) = leaves.prev_code(open) else {
        return false;
    };
    let is_keyword = NOT_CALLED.iter().any(|word| leaves.is_text(callee, word));
    let is_callee =
        leaves.is_word(callee) || CALLEE_ENDS.iter().any(|end| leaves.is_text(callee, end));
    // `constructor() : this(1)`
    let is_delegation = (leaves.is_text(callee, "this") || leaves.is_text(callee, "super"))
        && leaves
            .prev_code(callee)
            .is_some_and(|before| leaves.is_text(before, ":"));
    is_callee && !is_keyword && !model.constructor_calls.contains(&open) && !is_delegation
}

/// The length ktlint gives the line that holds `index`, without the line comment at its end. A line below a blank one
/// counts as empty, as ktlint reads it.
fn line_length(leaves: &Leaves, index: usize) -> usize {
    let has_break = |leaf: usize| leaves.text(leaf).contains('\n');
    let first = (0..index)
        .rev()
        .find(|&before| has_break(before) && !leaves.is_comment(before))
        .unwrap_or(0);
    let mut line = String::new();
    for leaf in first..leaves.len() {
        let is_past = leaf >= index && has_break(leaf);
        let is_before_comment =
            leaves.is_white(leaf) && leaves.kind(leaf + 1) == Some(Kind::LineComment);
        let is_line_end = is_before_comment && !leaves.is_line_break(leaf);
        if is_past || is_line_end || leaves.kind(leaf) == Some(Kind::LineComment) {
            break;
        }
        line.push_str(leaves.text(leaf));
    }
    let after = line
        .split_once('\n')
        .map_or(line.as_str(), |(_, rest)| rest);
    width_of(after.split('\n').next().unwrap_or_default())
}

/// `((First) -> Second)?` that does not fit its line opens and closes on lines of its own.
fn check_nullable_type(scope: &mut Scope<'_, '_>, list: &ParamList) {
    let leaves = &scope.model.leaves;
    let Some((open, close)) = nullable_wrapper(scope.model, list) else {
        return;
    };
    let line_start = (0..open)
        .rev()
        .find(|&index| leaves.is_line_break(index))
        .map_or(0, |index| index + 1);
    let is_indented = line_start > 0;
    let indent = if is_indented {
        width_of(leaves.indent_of(open))
    } else {
        0
    };
    let question = leaves.next_code(close);
    let end = indent + leaves.width(line_start, question + 1);
    if list.params.is_empty() || end <= scope.layout.max_line_length {
        return;
    }
    if !leaves.is_line_break(open + 1) {
        let offset = leaves.offset(open) + 1;
        scope.report.report_at(
            offset,
            "Expected new line before function type as it does not fit on a single line",
        );
    }
    if !leaves.is_first_on_line(close) {
        scope.flag(
            close,
            "Expected new line after function type as it does not fit on a single line",
        );
    }
}

/// The brackets around the function type of `list` when they hold nothing else and a `?` follows them.
fn nullable_wrapper(model: &Model, list: &ParamList) -> Option<(usize, usize)> {
    let leaves = &model.leaves;
    let mut start = model
        .modifiers_before(list.range.start)
        .map_or(list.range.start, |modifiers| modifiers.start);
    let mut before = leaves.prev_code(start)?;
    if leaves.is_text(before, ".") || leaves.is_text(before, "?.") {
        // a receiver: the type starts where the bracket around it opens
        let open = leaves.outer(start)?;
        start = leaves.next_code(open);
        before = open;
    }
    let close = leaves
        .partner(before)
        .filter(|_| leaves.is_text(before, "("))?;
    let is_whole = leaves.code_at(leaves.type_end(start)?) == close;
    let is_nullable = leaves.is_text(leaves.next_code(close), "?");
    (is_whole && is_nullable).then_some((before, close))
}
