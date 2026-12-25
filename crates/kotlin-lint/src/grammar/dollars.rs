//! Strings with an interpolation prefix, `$$"a $b $${c}"`, which the grammar does not know.
//!
//! The prefix becomes spaces and every `$` that is only text an underscore, which leaves a plain string.

use super::Edits;

const RAW_QUOTES: &str = "\"\"\"";
const QUOTE: &str = "\"";

/// Where the string that opens with `quotes` before `content` ends.
fn content_end(text: &str, content: usize, quotes: &str) -> Option<usize> {
    let rest = text.get(content..)?;
    if quotes == RAW_QUOTES {
        return rest.find(RAW_QUOTES).map(|length| content + length);
    }
    let mut is_escaped = false;
    for (offset, character) in rest.char_indices() {
        match character {
            '\n' => return None,
            _ if is_escaped => is_escaped = false,
            '\\' => is_escaped = true,
            '"' => return Some(content + offset),
            _ => {}
        }
    }
    None
}

/// Hides the `$` in `start..end` that interpolate nothing under a prefix of `prefix` of them.
fn hide_text(text: &str, start: usize, end: usize, prefix: usize, edits: &mut Edits) {
    let content = text.get(start..end).unwrap_or_default();
    let mut offset = 0;
    while let Some(found) = content.get(offset..).and_then(|rest| rest.find('$')) {
        let run_start = offset + found;
        let rest = content.get(run_start..).unwrap_or_default();
        let length = rest.bytes().take_while(|byte| *byte == b'$').count();
        let kept = usize::from(length >= prefix);
        for hidden in 0..length - kept {
            edits.put(start + run_start + hidden, '_');
        }
        offset = run_start + length;
    }
}

/// Rewrites each such string.
pub(super) fn hide(text: &str, edits: &mut Edits) {
    let mut position = 0;
    while let Some(found) = text.get(position..).and_then(|rest| rest.find("$$")) {
        let start = position + found;
        let rest = text.get(start..).unwrap_or_default();
        let prefix = rest.bytes().take_while(|byte| *byte == b'$').count();
        let opening = start + prefix;
        position = opening;
        let after = text.get(opening..).unwrap_or_default();
        let quotes = if after.starts_with(RAW_QUOTES) {
            RAW_QUOTES
        } else {
            QUOTE
        };
        let before = text.get(..start).unwrap_or_default().chars().next_back();
        // `$$` at the end of a string has text before it, a prefix has not
        let can_be_prefix = before.is_none_or(|character| " \t\r\n([{=,+:".contains(character));
        if !can_be_prefix || !after.starts_with(quotes) {
            continue;
        }
        let content = opening + quotes.len();
        let Some(end) = content_end(text, content, quotes) else {
            continue;
        };
        for offset in start..opening {
            edits.put(offset, ' ');
        }
        hide_text(text, content, end, prefix, edits);
        position = end + quotes.len();
    }
}
