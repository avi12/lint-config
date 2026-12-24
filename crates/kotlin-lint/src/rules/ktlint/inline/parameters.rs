//! `parameter-list-spacing`.

use std::ops::Range;

use super::Sink;
use super::syntax::{Kind, Outline, ParameterList};

const UNEXPECTED: &str = "Unexpected whitespace";
const NOT_SINGLE: &str = "Expected a single space";

/// One parameter: its tokens, the comments that belong to it included.
struct Parameter {
    /// The first token, a comment of its own included.
    start: usize,
    /// The first token of code.
    first: usize,
    /// The last token, a comment of its own included.
    end: usize,
    /// The comma or the closing bracket behind it.
    separator: usize,
}

/// Where a run of spaces lies in a list.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// Before the first parameter or behind the last one.
    Edge,
    /// Between a comma and the next parameter.
    Middle,
    /// Before a comma.
    BeforeComma,
    /// Before the first comma or bracket of a list that has comments of its own.
    NearComment,
}

/// The spaces inside a list of declared parameters.
pub(super) fn parameter_list_spacing(outline: &Outline, sink: &mut Sink) {
    for list in &outline.parameter_lists {
        let parameters = parameters_of(outline, list);
        let edge = if has_loose_comments(outline, list, &parameters) {
            Place::NearComment
        } else {
            Place::Edge
        };
        let count = parameters.len();
        if count == 0 {
            empty_list(outline, list, edge, sink);
            continue;
        }
        let mut from = list.open + 1;
        for (index, parameter) in parameters.iter().enumerate() {
            let before = if index == 0 { edge } else { Place::Middle };
            check_spaces(outline, from..parameter.start, before, sink);
            let behind = if index + 1 == count {
                edge
            } else {
                Place::BeforeComma
            };
            check_spaces(
                outline,
                parameter.end + 1..parameter.separator,
                behind,
                sink,
            );
            from = parameter.separator + 1;
            comma_spacing(outline, parameter.separator, sink);
            parameter_spacing(outline, parameter, sink);
        }
        check_spaces(outline, from..list.close, edge, sink);
    }
}

fn empty_list(outline: &Outline, list: &ParameterList, edge: Place, sink: &mut Sink) {
    let space = list.open + 1;
    if edge == Place::Edge && outline.is_space(space) {
        sink.add(outline.start(space), UNEXPECTED);
    }
}

fn check_spaces(outline: &Outline, tokens: Range<usize>, place: Place, sink: &mut Sink) {
    let is_before_comma = outline.symbol(tokens.end) == ",";
    for i in tokens.filter(|i| outline.is_space(*i)) {
        let is_break = outline.is_newline(i);
        let message = match place {
            Place::Edge if !is_break => Some(UNEXPECTED),
            Place::Edge | Place::NearComment if is_break && is_before_comma => Some(UNEXPECTED),
            Place::BeforeComma => Some(UNEXPECTED),
            Place::Middle if !is_break && outline.text(i) != " " => Some(NOT_SINGLE),
            _ => None,
        };
        if let Some(message) = message {
            sink.add(outline.start(i), message);
        }
    }
}

fn comma_spacing(outline: &Outline, i: usize, sink: &mut Sink) {
    let is_followed = outline.is_space(i + 1) || outline.symbol(i + 1) == ")";
    if outline.symbol(i) == "," && !is_followed {
        sink.add(outline.start(i), "Whitespace after ',' is missing");
    }
}

fn parameters_of(outline: &Outline, list: &ParameterList) -> Vec<Parameter> {
    let mut parameters = Vec::new();
    let mut from = list.open + 1;
    let mut i = from;
    while i <= list.close {
        let is_separator = i == list.close || outline.symbol(i) == ",";
        if !is_separator {
            i = outline.partner(i).max(i) + 1;
            continue;
        }
        let first = outline.next_code(from - 1);
        if first < i {
            parameters.push(Parameter {
                start: start_with_comments(outline, from, first),
                first,
                end: end_with_comments(outline, outline.previous_code(i), i),
                separator: i,
            });
        }
        from = i + 1;
        i += 1;
    }
    parameters
}

/// The first of the comments between `from` and `first` the parser puts inside the parameter: a `/** */`, or those on
/// lines of their own.
fn start_with_comments(outline: &Outline, from: usize, first: usize) -> usize {
    let is_doc = |i: &usize| outline.kind(*i) == Kind::DocComment;
    if let Some(doc) = (from..first).rev().find(is_doc) {
        return doc;
    }
    let has_blank_line = |i: usize| outline.text(i).matches('\n').count() > 1;
    (from..first)
        .rev()
        .take_while(|i| outline.is_comment(*i) || !has_blank_line(*i))
        .filter(|i| outline.is_comment(*i) && (*i == from || outline.is_newline(i - 1)))
        .last()
        .unwrap_or(first)
}

/// The last of the comments behind `last` on its line.
fn end_with_comments(outline: &Outline, last: usize, separator: usize) -> usize {
    (last + 1..separator)
        .take_while(|i| !outline.is_newline(*i))
        .filter(|i| outline.is_comment(*i))
        .last()
        .unwrap_or(last)
}

/// Whether the list has a comment that belongs to no parameter.
fn has_loose_comments(outline: &Outline, list: &ParameterList, parameters: &[Parameter]) -> bool {
    let mut from = list.open + 1;
    for parameter in parameters {
        let has_loose = (from..parameter.start)
            .chain(parameter.end + 1..parameter.separator)
            .any(|i| outline.is_comment(i));
        if has_loose {
            return true;
        }
        from = parameter.separator + 1;
    }
    (from..list.close).any(|i| outline.is_comment(i))
}

/// The spaces inside one parameter: behind its modifiers and around its colon.
fn parameter_spacing(outline: &Outline, parameter: &Parameter, sink: &mut Sink) {
    let modifiers = outline
        .modifier_list_at(parameter.first)
        .filter(|list| !list.is_of_type);
    for part in modifiers.iter().flat_map(|list| &list.parts) {
        let space = part.last + 1;
        let is_own_line = outline.is_newline(space) && part.is_annotation;
        if outline.is_space(space) && !is_own_line && outline.text(space) != " " {
            sink.add(outline.start(space), NOT_SINGLE);
        }
    }
    let mut name = modifiers.map_or(parameter.first, |list| list.next);
    if matches!(outline.keyword(name), "val" | "var") {
        name = outline.next_code(name);
    }
    let colon = outline.next_code(outline.partner(name).max(name));
    if outline.symbol(colon) != ":" || colon > parameter.end {
        return;
    }
    if outline.is_space(colon - 1) {
        sink.add(outline.start(colon - 1), UNEXPECTED);
    }
    let space = colon + 1;
    if !outline.is_space(space) {
        sink.add(outline.start(colon), "Whitespace after ':' is missing");
    } else if outline.text(space) != " " && !may_wrap(outline, space, sink.max_line_length) {
        sink.add(outline.start(space), NOT_SINGLE);
    }
}

/// Whether the type behind the space `i` may start a line: it has modifiers, or does not fit on the line before.
fn may_wrap(outline: &Outline, i: usize, max: usize) -> bool {
    if !outline.is_newline(i) {
        return false;
    }
    let has_modifiers = outline.modifier_list_at(outline.next_code(i)).is_some();
    let line_break = (0..i).rev().find(|near| outline.is_newline(*near));
    let indent = line_break
        .and_then(|near| outline.text(near).rsplit('\n').next())
        .map_or(0, str::len);
    let length = indent + outline.length_before(i) + 1 + outline.length_from(i + 1);
    has_modifiers || length > max
}
