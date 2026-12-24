//! `function-signature`: a signature takes one line, or one line per parameter, and its body starts where it fits.

use std::ops::Range;

use super::super::Scope;
use super::super::model::{Body, Function, Kind, Leaves, Model, Part, width_of};
use super::first_modifier;

/// From how many parameters on the official code style gives each its own line.
const MULTILINE_PARAMETER_COUNT: usize = 2;

/// The last line of a signature that is broken over lines and names no return type.
const BARE_LAST_LINE: &str = ") =";

pub(super) fn check(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    for function in &model.functions {
        let signature = signature_of(model, function);
        let has_comment = signature.clone().any(|index| {
            matches!(
                model.leaves.kind(index),
                Some(Kind::LineComment | Kind::BlockComment)
            )
        });
        if !has_comment {
            check_function(scope, function, &signature);
        }
    }
}

/// The leaves of the signature, up to and with the `{` or `=` of the body.
fn signature_of(model: &Model, function: &Function) -> Range<usize> {
    let leaves = &model.leaves;
    let start = match first_modifier(model, function.keyword) {
        None => function.keyword,
        Some((start, Some(Part::Context))) => {
            let list_end = model
                .modifiers_before(function.keyword)
                .and_then(|list| list.entries.iter().find(|entry| entry.start == start))
                .map_or(start, |entry| entry.end);
            if leaves.is_line_break(list_end) {
                list_end + 1
            } else {
                start
            }
        }
        Some((start, _)) => start,
    };
    let end = match function.body {
        Body::Block(last) | Body::Expression(last) => last + 1,
        Body::None => function.range.end,
    };
    start..end
}

fn check_function(scope: &mut Scope<'_, '_>, function: &Function, signature: &Range<usize>) {
    let leaves = &scope.model.leaves;
    let max = scope.layout.max_line_length;
    let params = &function.list.params;
    let close = function.list.range.end - 1;
    let indent = leaves.indent_of(function.range.start);
    let single_line = single_line_length(leaves, function, signature);
    let is_multiline = params.len() >= MULTILINE_PARAMETER_COUNT
        || params.iter().any(|param| {
            param.is_annotated || leaves.spans_lines(param.range.start, param.range.end)
        })
        || (!params.is_empty() && single_line > max);
    let mut last_line = single_line;
    if is_multiline {
        last_line = width_of(indent) + leaves.width(close, signature.end);
        check_multiline_list(scope, function);
    } else {
        check_single_line_list(scope, function);
    }
    match function.body {
        Body::Block(open) => {
            let is_spaced = leaves
                .white_before(open)
                .is_some_and(|white| leaves.text(white) == " ");
            if !is_spaced {
                scope.flag(open, "Expected a single space before body block");
            }
        }
        Body::Expression(equals) => {
            let text = leaves.joined(signature.start, signature.end);
            let is_bare = text
                .rsplit('\n')
                .next()
                .is_some_and(|line| line.trim_start() == BARE_LAST_LINE);
            check_expression(scope, equals + 1..function.range.end, last_line, is_bare);
        }
        Body::None => {}
    }
}

/// How long the line of the signature would be if the signature took only one.
fn single_line_length(leaves: &Leaves, function: &Function, signature: &Range<usize>) -> usize {
    let close = function.list.range.end - 1;
    let mut gaps: Vec<(usize, usize)> = function
        .list
        .params
        .iter()
        .enumerate()
        .map(|(index, param)| (param.range.start, usize::from(index > 0)))
        .collect();
    gaps.push((close, 0));
    if let Body::Block(open) = function.body {
        gaps.push((open, 1));
    }
    let wanted: usize = gaps.iter().map(|(_, space)| space).sum();
    let actual: usize = gaps
        .iter()
        .filter_map(|&(index, _)| leaves.white_before(index))
        .map(|white| width_of(leaves.text(white)))
        .sum();
    let indent = width_of(leaves.indent_of(function.range.start));
    let written = leaves.width(signature.start, signature.end);
    (indent + written + wanted).saturating_sub(actual)
}

fn check_multiline_list(scope: &mut Scope<'_, '_>, function: &Function) {
    let leaves = &scope.model.leaves;
    let indent = leaves.indent_of(function.range.start);
    let closing = format!("\n{indent}");
    let inner = format!("{closing}{}", " ".repeat(scope.layout.indent));
    let is_after = |index: usize, expected: &str| {
        leaves
            .white_before(index)
            .is_some_and(|white| leaves.text(white).replace('\r', "") == expected)
    };
    for (index, param) in function.list.params.iter().enumerate() {
        if is_after(param.range.start, &inner) {
            continue;
        }
        let message = if index == 0 {
            "Newline expected after opening parenthesis"
        } else {
            "Parameter should start on a newline"
        };
        scope.flag(param.range.start, message);
    }
    let close = function.list.range.end - 1;
    if !is_after(close, &closing) {
        scope.flag(close, "Newline expected before closing parenthesis");
    }
}

fn check_single_line_list(scope: &mut Scope<'_, '_>, function: &Function) {
    let leaves = &scope.model.leaves;
    let before_close = leaves.white_before(function.list.range.end - 1);
    let Some(first) = function.list.params.first() else {
        if let Some(white) = before_close {
            scope.flag(white, "No whitespace expected in empty parameter list");
        }
        return;
    };
    if leaves.white_before(first.range.start).is_some() {
        scope.flag(
            first.range.start,
            "No whitespace expected between opening parenthesis and first parameter name",
        );
    }
    if let Some(white) = before_close {
        scope.flag(
            white,
            "No whitespace expected between last parameter and closing parenthesis",
        );
    }
}

/// Checks where the expression in `body` (the leaves after the `=`) starts, given the length of the line up to it.
fn check_expression(
    scope: &mut Scope<'_, '_>,
    body: Range<usize>,
    last_line: usize,
    is_bare: bool,
) {
    let leaves = &scope.model.leaves;
    let white = leaves.is_white(body.start).then_some(body.start);
    let start = white.map_or(body.start, |white| white + 1);
    if start >= body.end {
        return;
    }
    let text = leaves.joined(start, body.end);
    let first_line = text.split('\n').next().map_or(0, width_of);
    let is_one_line = !text.contains('\n');
    let max = scope.layout.max_line_length;
    let does_fit = last_line + first_line < max;
    let line_break = white.filter(|&white| leaves.is_line_break(white));
    if let Some(line_break) = line_break {
        let is_annotated = leaves.is_annotation(leaves.code_at(start));
        if !is_annotated && does_fit && (is_one_line || is_bare) {
            scope.flag(
                line_break,
                "First line of body expression fits on same line as function signature",
            );
        }
        return;
    }
    if is_bare && does_fit {
        if white.is_none_or(|white| leaves.text(white) != " ") {
            scope.flag(start, "Single whitespace expected before expression body");
        }
        return;
    }
    if !does_fit || !is_one_line {
        scope.flag(start, "Newline expected before expression body");
    }
}
