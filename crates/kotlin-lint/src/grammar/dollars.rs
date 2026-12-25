//! Strings with an interpolation prefix, `$$"a $b $${c}"`, which the grammar does not know.
//!
//! The prefix becomes spaces and every `$` that is only text an underscore, which leaves a plain string.

use super::Edits;
use super::scanner::Scanner;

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

/// Rewrites each such string that stands in code rather than in the template of another one.
pub(super) fn hide(text: &str, edits: &mut Edits) {
    if !text.contains("$$\"") {
        return;
    }
    let mut scanner = Scanner::new(text, 0);
    while let Some(byte) = scanner.current() {
        if byte != b'$' {
            scanner.skip_piece();
            continue;
        }
        let start = scanner.position;
        while scanner.current() == Some(b'$') {
            scanner.position += 1;
        }
        let opening = scanner.position;
        if scanner.current() != Some(b'"') {
            continue;
        }
        let prefix = opening - start;
        scanner.skip_string(prefix);
        for offset in start..opening {
            edits.put(offset, ' ');
        }
        hide_text(text, opening, scanner.position, prefix, edits);
    }
}
