//! A class that delegates right before its body: `class Door : Panel by panel {`.
//!
//! The grammar takes the body for a lambda passed to `panel`. The `by` becomes a comma, which leaves two supertypes and
//! a class body.

use super::Edits;
use super::scanner::{Scanner, class_names};

const DELEGATION: &str = "by";

/// Words that cannot stand in a class header, so the class before them has no body.
const DECLARATIONS: [&str; 7] = [
    "class",
    "fun",
    "interface",
    "object",
    "typealias",
    "val",
    "var",
];

/// Whether a plain or qualified name, with or without arguments, and then `{` come next.
fn is_before_body(scanner: &mut Scanner<'_>) -> bool {
    scanner.skip_space();
    loop {
        if scanner.word().is_empty() {
            return false;
        }
        if scanner.current() != Some(b'.') {
            break;
        }
        scanner.position += 1;
    }
    if scanner.current() == Some(b'(') && !scanner.skip_brackets(b'(', b')') {
        return false;
    }
    scanner.skip_space();
    scanner.current() == Some(b'{')
}

/// Where the last `by` of the header the scanner stands in is, when the body follows its value.
fn last_delegation(scanner: &mut Scanner<'_>) -> Option<usize> {
    loop {
        scanner.skip_space();
        match scanner.current()? {
            b'(' if !scanner.skip_brackets(b'(', b')') => return None,
            b'<' if !scanner.skip_brackets(b'<', b'>') => return None,
            b'(' | b'<' => continue,
            b':' | b',' | b'.' | b'?' | b'@' => {
                scanner.position += 1;
                continue;
            }
            _ => {}
        }
        let start = scanner.position;
        let word = scanner.word();
        if word.is_empty() || DECLARATIONS.contains(&word) {
            return None;
        }
        if word == DELEGATION && is_before_body(scanner) {
            return Some(start);
        }
    }
}

/// Puts a comma for each such `by`.
pub(super) fn split(text: &str, edits: &mut Edits) {
    if !text.contains(" by ") {
        return;
    }
    for position in class_names(text) {
        if let Some(start) = last_delegation(&mut Scanner::new(text, position)) {
            edits.put(start, ',');
            edits.put(start + 1, ' ');
        }
    }
}
