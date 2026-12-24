//! The rules about the head of a function.

use super::Sink;
use super::syntax::{Kind, Outline};

const UNEXPECTED: &str = "Unexpected whitespace";

/// One space behind `fun`.
pub(super) fn keyword_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        if outline.keyword(i) != "fun" {
            continue;
        }
        let after = i + 1;
        if outline.is_space(after) && outline.text(after) != " " {
            sink.add(
                outline.start(after),
                "Single space expected after the fun keyword",
            );
        }
        if outline.kind(after) == Kind::Word {
            sink.add(
                outline.start(after),
                "Space expected between the fun keyword and backtick",
            );
        }
    }
}

/// `): Type`
pub(super) fn return_type_spacing(outline: &Outline, sink: &mut Sink) {
    for function in &outline.functions {
        let colon = function.colon;
        if colon == 0 {
            continue;
        }
        if outline.is_space(colon - 1) {
            sink.add(outline.start(colon - 1), UNEXPECTED);
        }
        if outline.text(colon + 1) != " " && fits_on_line(outline, colon, sink.max_line_length) {
            sink.add(
                outline.start(colon),
                "Single space expected between colon and return type",
            );
        }
    }
}

/// Whether the line of the colon, a space and the line of the type fit in `max` characters.
fn fits_on_line(outline: &Outline, colon: usize, max: usize) -> bool {
    let before = outline.length_before(colon);
    // ktlint counts what follows the space, and nothing when there is no space
    let after = if outline.is_space(colon + 1) {
        outline.length_from(colon + 2)
    } else {
        0
    };
    before + ": ".len() + after <= max
}

/// `) {` and `) = value`
pub(super) fn body_spacing(outline: &Outline, sink: &mut Sink) {
    for function in &outline.functions {
        if function.assignment != 0 {
            assignment_spacing(outline, function.assignment, sink);
        }
        if function.block != 0 && outline.text(function.block - 1) != " " {
            sink.add(
                outline.start(function.block),
                "Expected a single white space before start of function body",
            );
        }
    }
}

fn assignment_spacing(outline: &Outline, i: usize, sink: &mut Sink) {
    if !outline.is_space(i - 1) {
        sink.add(
            outline.start(i),
            "Expected a single white space before assignment of expression body",
        );
    } else if outline.text(i - 1) != " " {
        sink.add(outline.start(i - 1), UNEXPECTED);
    }
    if outline.text(i + 1) != " " && !outline.is_newline(i + 1) {
        sink.add(
            outline.start(i),
            "Expected a single white space between assignment and expression body on same line",
        );
    }
}

/// No spaces around the type a function extends.
pub(super) fn receiver_spacing(outline: &Outline, sink: &mut Sink) {
    for function in &outline.functions {
        if function.receiver == 0 {
            continue;
        }
        let end = if function.name == 0 {
            function.parameters
        } else {
            function.name
        };
        let mut type_end = outline.previous_code(outline.previous_code(end));
        for i in type_end + 1..function.parameters {
            if outline.is_space(i) {
                sink.add(outline.start(i), UNEXPECTED);
            }
        }
        while outline.symbol(type_end) == "?" {
            if outline.is_space(type_end - 1) {
                sink.add(outline.start(type_end - 1), UNEXPECTED);
            }
            type_end = outline.previous_code(type_end);
        }
    }
}

/// No space between a function's name and its parameters.
pub(super) fn name_spacing(outline: &Outline, sink: &mut Sink) {
    for function in &outline.functions {
        if function.name != 0 && outline.is_space(function.name + 1) {
            sink.add(outline.start(function.name + 1), UNEXPECTED);
        }
    }
}
