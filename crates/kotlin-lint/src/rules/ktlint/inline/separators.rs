//! `colon-spacing`, `comma-spacing`, `dot-spacing`, `double-colon-spacing` and `range-spacing`.

use super::Sink;
use super::syntax::{Outline, Role};

/// The spaces around a colon, by what the colon belongs to.
pub(super) fn colon_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        if outline.symbol(i) != ":" {
            continue;
        }
        let wants_before = outline.role(i) == Role::SpacedColon;
        let wants_after = outline.role(i) != Role::TargetColon;
        if outline.is_newline(i - 1) {
            sink.add(outline.start(i - 1), "Unexpected newline before \":\"");
        }
        if outline.is_inline_space(i - 1) && !wants_before {
            sink.add(outline.start(i), "Unexpected spacing before \":\"");
        }
        if outline.is_inline_space(i + 1) && !wants_after {
            sink.add(outline.start(i), "Unexpected spacing after \":\"");
        }
        let is_missing_before = wants_before && !outline.is_space(i - 1);
        let is_missing_after = wants_after && !outline.is_space(i + 1);
        match (is_missing_before, is_missing_after) {
            (true, true) => sink.add(outline.start(i), "Missing spacing around \":\""),
            (true, false) => sink.add(outline.start(i), "Missing spacing before \":\""),
            (false, true) => sink.add(outline.end(i), "Missing spacing after \":\""),
            (false, false) => {}
        }
    }
}

/// No space before a comma, one after it.
pub(super) fn comma_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        if outline.symbol(i) != "," || outline.is_in_string(i) {
            continue;
        }
        if outline.is_space(i - 1) {
            sink.add(outline.start(i - 1), "Unexpected spacing before \",\"");
        }
        let is_last = matches!(outline.symbol(i + 1), ")" | "]" | ">");
        if !outline.is_space(i + 1) && !is_last {
            sink.add(outline.end(i), "Missing spacing after \",\"");
        }
    }
}

/// No spaces around a dot; a line may break before it.
pub(super) fn dot_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let is_nullable = outline.role(i) == Role::NullableDot;
        if outline.symbol(i) != "." && !is_nullable {
            continue;
        }
        if !is_nullable && outline.is_inline_space(i - 1) {
            sink.add(outline.start(i - 1), "Unexpected spacing before \".\"");
        }
        if outline.is_space(i + 1) {
            sink.add(outline.start(i + 1), "Unexpected spacing after \".\"");
        }
    }
}

/// No spaces around `::`, but for the one before a reference without a receiver.
pub(super) fn double_colon_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        if outline.symbol(i) == "::" {
            let has_before = has_space_before_reference(outline, i);
            sink.add_unexpected(outline, i, (has_before, outline.is_space(i + 1)));
        }
    }
}

fn has_space_before_reference(outline: &Outline, i: usize) -> bool {
    if !outline.is_space(i - 1) {
        return false;
    }
    if outline.keyword(outline.next_code(i)) == "class" {
        return true;
    }
    let has_receiver = outline.ends_operand(outline.previous_code(i));
    outline.is_inline_space(i - 1) && (has_receiver || outline.text(i - 1).len() > 1)
}

/// No spaces around `..` and `..<`.
pub(super) fn range_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        if matches!(outline.symbol(i), ".." | "..<") {
            sink.add_unexpected(
                outline,
                i,
                (outline.is_space(i - 1), outline.is_space(i + 1)),
            );
        }
    }
}
