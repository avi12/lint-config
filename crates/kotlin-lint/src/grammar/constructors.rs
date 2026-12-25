//! A primary constructor that starts on a line after its class name: `class A\ninternal actual constructor()`.
//!
//! With more than one modifier the grammar ends the class at its name and reads the rest as loose statements. The line
//! breaks between the two become spaces.

use super::Edits;
use super::scanner::{Scanner, class_names};

const CONSTRUCTOR: &str = "constructor";

/// What can stand before the word `constructor`.
const MODIFIERS: [&str; 6] = [
    "actual",
    "expect",
    "internal",
    "private",
    "protected",
    "public",
];

/// Whether only modifiers and annotations stand between here and the word `constructor`.
fn reaches_constructor(header: &mut Scanner<'_>) -> bool {
    header.skip_space();
    if header.word().is_empty() {
        return false;
    }
    if header.current() == Some(b'<') && !header.skip_brackets(b'<', b'>') {
        return false;
    }
    loop {
        header.skip_space();
        if header.current() == Some(b'@') {
            if !header.skip_annotation() {
                return false;
            }
            continue;
        }
        let word = header.word();
        if word == CONSTRUCTOR {
            return true;
        }
        if !MODIFIERS.contains(&word) {
            return false;
        }
    }
}

/// Puts each such constructor on the line of its class.
pub(super) fn join(text: &str, edits: &mut Edits) {
    if !text.contains(CONSTRUCTOR) {
        return;
    }
    for position in class_names(text) {
        let mut header = Scanner::new(text, position);
        if reaches_constructor(&mut header) {
            for offset in header.breaks {
                edits.put(offset, ' ');
            }
        }
    }
}
