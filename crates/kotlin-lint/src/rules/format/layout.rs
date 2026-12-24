//! Whitespace and offsets as ktlint counts them.

use std::ops::Range;

/// Whether `symbol` is whitespace to Kotlin (a `\r` counts, so that a file with Windows line ends reads the same).
pub(in crate::rules) fn is_space(symbol: char) -> bool {
    matches!(symbol, ' ' | '\t' | '\n' | '\r' | '\u{c}')
}

/// How many line breaks `text` holds.
pub(in crate::rules) fn newlines(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count()
}

/// Whether `text` is nothing but whitespace.
pub(in crate::rules) fn is_blank(text: &str) -> bool {
    text.chars().all(is_space)
}

/// The byte offset `units` UTF-16 units after `from`, line ends counting as one: how ktlint counts offsets.
pub(in crate::rules) fn advance(text: &str, from: usize, units: usize) -> usize {
    let (offset, rest) = advance_within(text, from, units);
    let width = text.get(offset..).and_then(|after| after.chars().next());
    offset + width.filter(|_| rest > 0).map_or(0, char::len_utf8)
}

/// Like [`advance`], but gives the start of the character the place lies in, and the units from there to it.
pub(in crate::rules) fn advance_within(text: &str, from: usize, units: usize) -> (usize, usize) {
    if units == 0 {
        return (from, 0);
    }
    let mut left = units;
    for (index, symbol) in text.get(from..).unwrap_or_default().char_indices() {
        if left < symbol.len_utf16() {
            return (from + index, left);
        }
        if symbol == '\r' {
            continue;
        }
        left -= symbol.len_utf16();
    }
    (text.len(), 0)
}

/// The whitespace that ends at the byte `end`.
pub(in crate::rules) fn run_before(text: &str, end: usize) -> Range<usize> {
    let before = text.get(..end).unwrap_or_default();
    before.trim_end_matches(is_space).len()..end
}

/// The whitespace that starts at the byte `start`.
pub(in crate::rules) fn run_after(text: &str, start: usize) -> Range<usize> {
    let after = text.get(start..).unwrap_or_default();
    let length = after.len() - after.trim_start_matches(is_space).len();
    start..start + length
}

/// Where the second line break of the whitespace `gap` (which starts at `start`) is.
pub(in crate::rules) fn second_line_break(gap: &str, start: usize) -> Option<usize> {
    let first = gap.find('\n')?;
    let second = first + 1 + gap.get(first + 1..)?.find('\n')?;
    let has_return = gap.get(..second)?.ends_with('\r');
    Some(start + second - usize::from(has_return))
}
