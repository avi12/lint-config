//! A class body whose last member shares its line with the closing brace: `class Door { val size = 1 }`.
//!
//! The grammar wants a line break or a semicolon after a member, and reads such a body as that of an enum, full of
//! errors. The space before the brace becomes a semicolon.

use super::Edits;
use super::scanner::{Scanner, class_names};

/// What needs no semicolon after it.
const ENDS: [char; 3] = ['{', ';', ','];

/// Where the semicolon goes in the body of the class whose name comes next.
fn semicolon_offset(text: &str, position: usize) -> Option<usize> {
    let mut scanner = Scanner::new(text, position);
    while scanner.header_word().is_some() {}
    let is_closed = scanner.current() == Some(b'{') && scanner.skip_brackets(b'{', b'}');
    let brace = scanner.position.checked_sub(1).filter(|_| is_closed)?;
    let before = text.get(..brace)?;
    let member = before.trim_end_matches([' ', '\t']);
    let has_space = member.len() < before.len();
    let has_member = !member.ends_with(['\r', '\n']) && !member.ends_with(ENDS);
    (has_space && has_member).then_some(member.len())
}

/// Ends the last member of each such body.
pub(super) fn end_members(text: &str, edits: &mut Edits) {
    for position in class_names(text) {
        if let Some(offset) = semicolon_offset(text, position) {
            edits.put(offset, ';');
        }
    }
}
