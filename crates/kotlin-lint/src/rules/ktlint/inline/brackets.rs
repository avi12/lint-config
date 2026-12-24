//! `curly-spacing` and `square-brackets-spacing`.

use super::Sink;
use super::syntax::{Kind, Outline, Role};

/// What may follow a `}` directly, and never behind a space.
const TIGHT_AFTER_BRACE: [&str; 12] = [
    ".", ",", "]", ")", ";", "?.", "!!", "[", "(", "::", "..", "..<",
];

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
