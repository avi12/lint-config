//! `keyword-spacing`, `then-spacing` and `try-catch-finally-spacing`.

use super::Sink;
use super::syntax::{BlockOwner, Outline, Role};

/// The hard keywords a space follows; `catch` and `finally` are the clauses.
const SPACED_KEYWORDS: [&str; 7] = ["do", "else", "for", "if", "try", "when", "while"];

/// Whether the token `i` is the `else` of an `if` rather than of a `when`.
fn is_else_of_if(outline: &Outline, i: usize) -> bool {
    outline.keyword(i) == "else" && outline.symbol(outline.next_code(i)) != "->"
}

/// A space behind a control keyword, none behind `get` and `set`, and `else` on the line of its `}`.
pub(super) fn keyword_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let word = outline.text(i);
        let is_clause = outline.role(i) == Role::Clause;
        let is_spaced = is_clause || SPACED_KEYWORDS.contains(&outline.keyword(i));
        if is_spaced && !outline.is_space(i + 1) {
            sink.add(outline.end(i), format!("Missing spacing after \"{word}\""));
        }
        let is_accessor = outline.role(i) == Role::Accessor;
        let is_before_list = is_accessor && outline.symbol(outline.next_code(i)) == "(";
        if is_before_list && outline.is_space(i + 1) {
            sink.add(
                outline.start(i),
                format!("Unexpected spacing after \"{word}\""),
            );
        }
        if is_after_broken_block(outline, i) {
            sink.add(
                outline.start(i),
                format!("Unexpected newline before \"{word}\""),
            );
        }
    }
}

/// Whether `i` is a clause or an `else` on the line after the `}` it continues.
fn is_after_broken_block(outline: &Outline, i: usize) -> bool {
    if !outline.is_newline(i - 1) || outline.symbol(i.saturating_sub(2)) != "}" {
        return false;
    }
    match outline.role_of_opening(i - 2) {
        Role::Block(BlockOwner::Then) => is_else_of_if(outline, i),
        Role::Block(_) => outline.role(i) == Role::Clause,
        _ => false,
    }
}

/// A space on both sides of the first branch of an `if`.
pub(super) fn then_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        if outline.role(i) == Role::IfCondition {
            let then = outline.next_code(outline.partner(i));
            if !outline.is_space(then - 1) {
                sink.add(
                    outline.start(then),
                    "Expected a whitespace before 'then' block",
                );
            }
        }
        if !is_else_of_if(outline, i) {
            continue;
        }
        let last = outline.previous_code(i);
        if !outline.is_space(last + 1) {
            sink.add(
                outline.end(last),
                "Expected a whitespace after 'then' block",
            );
        }
    }
}

/// The blocks of a `try` over several lines, its clauses on the line of the `}` before them.
pub(super) fn try_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let is_block = matches!(
            outline.role(i),
            Role::Block(BlockOwner::Try | BlockOwner::Catch | BlockOwner::Finally)
        );
        let is_clause = outline.role(i) == Role::Clause;
        if !is_block && !is_clause {
            continue;
        }
        let around = if is_clause { outline.next_code(i) } else { i };
        for between in outline.previous_code(i) + 1..around {
            if outline.is_comment(between) {
                sink.add(
                    outline.start(between),
                    "No comment expected at this location",
                );
            }
        }
        if is_block {
            block_spacing(outline, i, sink);
            continue;
        }
        let before = (0..i).rev().find(|near| !outline.is_comment(*near));
        if before.is_some_and(|near| outline.text(near) != " ") {
            let name = outline.text(i);
            sink.add(
                outline.start(i),
                format!("A single space is required before '{name}'"),
            );
        }
    }
}

fn block_spacing(outline: &Outline, open: usize, sink: &mut Sink) {
    let close = outline.partner(open);
    let first = (open + 1..=close).find(|near| !outline.is_comment(*near));
    if first.is_some_and(|near| !outline.starts_with_break(near)) {
        sink.add(outline.end(open), "Expected a newline after '{'");
    }
    let last = (open..close).rev().find(|near| !outline.is_comment(*near));
    if last.is_some_and(|near| !outline.starts_with_break(near)) {
        sink.add(outline.start(close), "Expected a newline before '}'");
    }
}
