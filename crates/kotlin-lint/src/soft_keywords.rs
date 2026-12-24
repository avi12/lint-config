//! Soft keywords used as plain names, hidden from a grammar that reads them as keywords.
//!
//! Kotlin lets `open`, `inline` or `by` name a variable or a function; tree-sitter-kotlin-ng does not, and one such
//! name can turn the whole file into an error. The parser is given a copy in which each such name is written with a
//! capital: the same length, so every byte offset of the tree still fits the real text, which is what the rules read.

use std::borrow::Cow;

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

fn is_word(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || !byte.is_ascii()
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

/// The text to parse: `text` itself, or a copy of the same length with the names in question capitalised.
pub(crate) fn hide_names(text: &str) -> Cow<'_, str> {
    let bytes = text.as_bytes();
    let mut hidden: Vec<usize> = Vec::new();
    let mut start = 0;
    while let Some(byte) = bytes.get(start) {
        if !is_word(*byte) {
            start += 1;
            continue;
        }
        let length = bytes
            .get(start..)
            .unwrap_or_default()
            .iter()
            .take_while(|next| is_word(**next))
            .count();
        let end = start + length;
        let word = text.get(start..end).unwrap_or_default();
        let is_soft = word == DELEGATION || MODIFIERS.contains(&word);
        if is_soft && is_name(bytes, start, end, word) {
            hidden.push(start);
        }
        start = end;
    }
    if hidden.is_empty() {
        return Cow::Borrowed(text);
    }
    let mut copy = text.to_owned();
    for index in hidden {
        if let Some(letter) = copy.get_mut(index..=index) {
            letter.make_ascii_uppercase();
        }
    }
    Cow::Owned(copy)
}

#[cfg(test)]
mod tests {
    use super::hide_names;

    #[test]
    fn names_are_hidden_and_keywords_stay() {
        assert_eq!(hide_names("val open = open(data)"), "val Open = Open(Data)");
        assert_eq!(
            hide_names("fun f(by: Int) = it.data"),
            "fun f(By: Int) = it.Data"
        );
        for kept in [
            "open class Door",
            "private val size by lazy { 1 }",
            "val run: suspend () -> Unit",
            "data class Point(val x: Int)",
            "override @Test fun f() {}",
        ] {
            assert_eq!(hide_names(kept), kept);
        }
    }
}
