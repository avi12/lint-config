//! Soft keywords used as plain names, hidden from a grammar that reads them as keywords.
//!
//! Kotlin lets `open`, `inline` or `by` name a variable or a function; tree-sitter-kotlin-ng does not, and one such
//! name can turn the whole file into an error. Each is written with a capital instead.

use super::{Edits, is_word, word_end};

/// Words that are a modifier only when a declaration follows them.
const MODIFIERS: [&str; 24] = [
    "abstract",
    "actual",
    "annotation",
    "companion",
    "const",
    "crossinline",
    "data",
    "enum",
    "expect",
    "external",
    "final",
    "infix",
    "inline",
    "inner",
    "internal",
    "lateinit",
    "noinline",
    "open",
    "operator",
    "override",
    "sealed",
    "suspend",
    "tailrec",
    "vararg",
];

/// Joins a type or a property to its delegate, with a space on both sides.
const DELEGATION: &str = "by";

/// Words that start an accessor of a property.
const ACCESSORS: [&str; 2] = ["get", "set"];

/// Words the grammar takes for an operator even when a digit follows: `in1`.
const OPERATORS: [&str; 3] = ["as", "in", "is"];

fn is_hidden(bytes: &[u8], start: usize, end: usize, word: &str) -> bool {
    if word == DELEGATION || MODIFIERS.contains(&word) {
        return is_name(bytes, start, end, word);
    }
    if ACCESSORS.contains(&word) {
        return is_accessor_name(bytes, start, end);
    }
    OPERATORS.iter().any(|operator| {
        word.strip_prefix(operator)
            .is_some_and(|rest| rest.starts_with(|next: char| next.is_ascii_digit()))
    })
}

/// Whether `get` or `set` is a variable: an accessor has parentheses or ends its line, and `@get:` is a target.
fn is_accessor_name(bytes: &[u8], start: usize, end: usize) -> bool {
    let before = bytes.get(..start).unwrap_or_default();
    let after = bytes.get(end..).unwrap_or_default();
    let next = after.iter().find(|byte| !matches!(byte, b' ' | b'\t'));
    let can_be_accessor =
        next.is_none_or(|byte| matches!(byte, b'(' | b'\r' | b'\n' | b';' | b'}' | b'/' | b'@'));
    !(can_be_accessor || before.ends_with(b"@"))
}

/// Whether the word at `start..end` is a name rather than a keyword, judged by what touches it.
fn is_name(bytes: &[u8], start: usize, end: usize, word: &str) -> bool {
    let before = bytes.get(..start).unwrap_or_default();
    let after = bytes.get(end..).unwrap_or_default();
    let is_qualified = before.ends_with(b".") || before.ends_with(b"::");
    if is_qualified {
        return true;
    }
    let next = after.iter().find(|byte| !byte.is_ascii_whitespace());
    let is_followed_by_word =
        next.is_some_and(|byte| is_word(*byte) || matches!(byte, b'@' | b'`'));
    if word == DELEGATION {
        let is_spaced = after.first().is_some_and(u8::is_ascii_whitespace);
        let can_start_expression =
            is_followed_by_word || next.is_some_and(|byte| matches!(byte, b'(' | b'{' | b'"'));
        return !(is_spaced && can_start_expression);
    }
    // `suspend () -> Unit` and `suspend { }` are keywords too; `/` starts a comment between modifiers
    let is_suspend_type = word == "suspend" && next.is_some_and(|byte| matches!(byte, b'(' | b'{'));
    let is_comment_next = next == Some(&b'/');
    !(is_followed_by_word || is_suspend_type || is_comment_next)
}

/// Capitalises the names in question.
pub(super) fn hide(text: &str, edits: &mut Edits) {
    let bytes = text.as_bytes();
    let mut start = 0;
    while let Some(byte) = bytes.get(start) {
        if !is_word(*byte) {
            start += 1;
            continue;
        }
        let end = word_end(bytes, start);
        let word = text.get(start..end).unwrap_or_default();
        if is_hidden(bytes, start, end, word) {
            let capital = word
                .chars()
                .next()
                .map(|letter| letter.to_ascii_uppercase());
            edits.0.extend(capital.map(|letter| (start, letter)));
        }
        start = end;
    }
}
