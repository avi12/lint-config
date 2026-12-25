//! A modifier right after an annotation at the top of a file: `@Api const val SIZE = 1`.
//!
//! The grammar reads some of them as names there, and the declaration as an expression. Each is written as another
//! modifier of the same length, which it does read; the rules see the real word, as they read the real text.

use super::scanner::Scanner;
use super::{Edits, is_word};

/// The words it misreads there, with their stand-ins. `enum` and `annotation` have none that fits.
const STAND_INS: [(&str, &str); 5] = [
    ("actual", "public"),
    ("const", "final"),
    ("data", "open"),
    ("expect", "public"),
    ("operator", "external"),
];

/// The modifier it misreads before `object` alone; `data class` is read right.
const OBJECT_MODIFIER: &str = "data";

/// What may follow a modifier: another one or the word of a declaration.
const FOLLOWERS: [&str; 25] = [
    "abstract",
    "annotation",
    "class",
    "const",
    "data",
    "enum",
    "external",
    "final",
    "fun",
    "infix",
    "inline",
    "interface",
    "internal",
    "object",
    "open",
    "operator",
    "private",
    "public",
    "sealed",
    "suspend",
    "tailrec",
    "typealias",
    "val",
    "value",
    "var",
];

/// Whether the word that comes next shows that `modifier` before it is one, not a name such as `actual to expect`.
fn is_modifier(modifier: &str, scanner: &mut Scanner<'_>) -> bool {
    scanner.skip_space();
    let next = scanner.word();
    if modifier == OBJECT_MODIFIER {
        return next == "object";
    }
    FOLLOWERS.contains(&next)
}

/// Puts a stand-in for each.
pub(super) fn replace(text: &str, edits: &mut Edits) {
    let bytes = text.as_bytes();
    for (start, _) in text.match_indices('@') {
        // The `@` of `return@map` starts no annotation
        let before = start.checked_sub(1).and_then(|index| bytes.get(index));
        let mut scanner = Scanner::new(text, start);
        if before.is_some_and(|byte| is_word(*byte)) || !scanner.skip_annotation() {
            continue;
        }
        scanner.skip_space();
        let word_start = scanner.position;
        let word = scanner.word();
        let Some((_, stand_in)) = STAND_INS.iter().find(|(real, _)| *real == word) else {
            continue;
        };
        if is_modifier(word, &mut scanner) {
            for (offset, letter) in stand_in.char_indices() {
                edits.put(word_start + offset, letter);
            }
        }
    }
}
