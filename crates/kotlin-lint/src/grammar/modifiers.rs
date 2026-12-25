//! A modifier right after an annotation at the top of a file: `@Api const val SIZE = 1`.
//!
//! The grammar reads some of them as names there, and the declaration as an expression. Each is written as another
//! modifier of the same length, which it does read; the rules see the real word, as they read the real text.

use super::Edits;
use super::scanner::Scanner;

/// The words it misreads there, with their stand-ins. `enum` and `annotation` have none that fits.
const STAND_INS: [(&str, &str); 4] = [
    ("actual", "public"),
    ("const", "final"),
    ("expect", "public"),
    ("operator", "external"),
];

/// Puts a stand-in for each.
pub(super) fn replace(text: &str, edits: &mut Edits) {
    for (start, _) in text.match_indices('@') {
        let mut scanner = Scanner::new(text, start);
        if !scanner.skip_annotation() {
            continue;
        }
        scanner.skip_space();
        let word_start = scanner.position;
        let word = scanner.word();
        let stand_in = STAND_INS.iter().find(|(real, _)| *real == word);
        let is_before_word = scanner.current() == Some(b' ');
        if let Some((_, replacement)) = stand_in.filter(|_| is_before_word) {
            for (offset, letter) in replacement.char_indices() {
                edits.put(word_start + offset, letter);
            }
        }
    }
}
