//! `paren-spacing`, `curly-spacing` and `square-brackets-spacing`.

use super::Sink;
use super::syntax::{Kind, Outline, Role};

/// What may follow a `}` directly, and never behind a space.
const TIGHT_AFTER_BRACE: [&str; 12] = [
    ".", ",", "]", ")", ";", "?.", "!!", "[", "(", "::", "..", "..<",
];

/// No spaces inside round brackets, nor before those of a list.
pub(super) fn parenthesis_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let symbol = outline.symbol(i);
        if !matches!(symbol, "(" | ")") || outline.partner(i) == 0 {
            continue;
        }
        let has_before = if symbol == "(" {
            has_space_before_opening(outline, i)
        } else {
            has_space_before_closing(outline, i)
        };
        let has_after = symbol == "(" && has_space_after_opening(outline, i);
        sink.add_unexpected(outline, i, (has_before, has_after));
    }
}

fn has_space_before_opening(outline: &Outline, i: usize) -> bool {
    let role = outline.role(i);
    if outline.is_newline(i - 1) {
        return matches!(role, Role::IfCondition | Role::Condition);
    }
    if !outline.is_space(i - 1) {
        return false;
    }
    let before = i - 2;
    let is_keyword = matches!(outline.role(before), Role::Accessor | Role::Clause)
        || (role == Role::Parameters && outline.text(before) == "constructor");
    let is_after_name = outline.kind(before) == Kind::Word && !is_keyword;
    match role {
        Role::SuperArguments | Role::KeywordParameters => true,
        Role::Arguments | Role::AnnotationArguments | Role::Parameters => {
            is_after_name || outline.keyword(before) == "super"
        }
        _ => false,
    }
}

fn has_space_before_closing(outline: &Outline, i: usize) -> bool {
    let open = outline.partner(i);
    let is_empty = open + 2 >= i;
    if !outline.is_space(i - 1) || is_empty {
        return false;
    }
    !outline.is_newline(i - 1) || !outline.has_newline_between(open, i - 1)
}

fn has_space_after_opening(outline: &Outline, i: usize) -> bool {
    let next = i + 1;
    let is_break_alone =
        outline.is_newline(next) && !has_break_between_items(outline, next + 1, outline.partner(i));
    if is_break_alone {
        return true;
    }
    let is_before_comment = outline.is_comment(next + 1);
    let is_empty = outline.symbol(next + 1) == ")";
    outline.is_space(next) && !is_before_comment && (!outline.is_newline(next) || is_empty)
}

/// Whether a line breaks between two items of a list, or before its end: breaks inside an item do not count.
fn has_break_between_items(outline: &Outline, from: usize, close: usize) -> bool {
    let mut i = from;
    while i < close {
        i = outline.partner(i).max(i);
        let is_between_items = [i - 1, i + 1]
            .into_iter()
            .any(|near| outline.symbol(near) == "," || outline.is_comment(near));
        if outline.is_newline(i) && (is_between_items || i + 1 == close) {
            return true;
        }
        i += 1;
    }
    false
}

/// Spaces on both sides of curly brackets.
pub(super) fn curly_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let symbol = outline.symbol(i);
        if !matches!(symbol, "{" | "}") || outline.is_in_string(i) {
            continue;
        }
        let is_spaced = if symbol == "{" {
            opening_brace(outline, i, sink)
        } else {
            closing_brace(outline, i, sink)
        };
        match is_spaced {
            (false, false) => sink.add(
                outline.start(i),
                format!("Missing spacing around \"{symbol}\""),
            ),
            (false, true) => sink.add(
                outline.start(i),
                format!("Missing spacing before \"{symbol}\""),
            ),
            (true, false) => sink.add(
                outline.end(i),
                format!("Missing spacing after \"{symbol}\""),
            ),
            (true, true) => {}
        }
    }
}

/// Whether the `{` at `i` has the spacing it needs before and after; adds spacing it must not have.
fn opening_brace(outline: &Outline, i: usize, sink: &mut Sink) -> (bool, bool) {
    let role = outline.role(i);
    let previous = outline.symbol(i - 1);
    let is_tight_lambda = matches!(previous, "(" | "[") && role == Role::Lambda;
    let is_after_tight = matches!(outline.symbol(i.saturating_sub(2)), "(" | "@");
    if outline.is_inline_space(i - 1) && is_after_tight {
        sink.add(outline.start(i), "Unexpected space before \"{\"");
    }
    let is_body = matches!(role, Role::Block(_) | Role::ClassBody | Role::EnumBody);
    if outline.is_newline(i - 1) && is_body {
        sink.add(outline.start(i), "Unexpected newline before \"{\"");
    }
    let has_before = outline.is_space(i - 1) || previous == "@" || is_tight_lambda;
    let has_after = outline.is_space(i + 1) || outline.symbol(i + 1) == "}";
    (has_before, has_after)
}

/// Whether the `}` at `i` has the spacing it needs before and after; adds spacing it must not have.
fn closing_brace(outline: &Outline, i: usize, sink: &mut Sink) -> (bool, bool) {
    let is_tight = |next: usize| TIGHT_AFTER_BRACE.contains(&outline.symbol(next));
    if outline.is_inline_space(i + 1) && is_tight(i + 2) {
        sink.add(outline.start(i), "Unexpected space after \"}\"");
    }
    let has_before = outline.is_space(i - 1) || outline.symbol(i - 1) == "{";
    let is_last = outline.kind(i + 1) == Kind::Edge;
    let has_after = is_last || outline.is_space(i + 1) || is_tight(i + 1);
    (has_before, has_after)
}

/// No spaces inside square brackets, nor before those of an index.
pub(super) fn square_bracket_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let symbol = outline.symbol(i);
        if !matches!(symbol, "[" | "]") {
            continue;
        }
        let is_opening = symbol == "[";
        let is_collection = is_opening && !outline.ends_operand(outline.previous_code(i));
        let has_before = outline.is_inline_space(i - 1) && !is_collection;
        let has_after = is_opening && outline.is_inline_space(i + 1);
        sink.add_unexpected(outline, i, (has_before, has_after));
    }
}
