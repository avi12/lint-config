//! ktlint rules about blank lines, comments and naming leftovers.
//!
//! ktlint also has `discouraged-comment-location`, a deprecated rule that checks nothing any more.
//!
//! What the parser loses, these rules do not see: a declaration after `@Name init {}` or `@Name set` in a class, the
//! primary constructor of a class with a blank line before it, and a block comment between the modifiers of a
//! declaration.

mod backing;
mod comments;
mod declarations;
mod family;
mod kdoc;
mod lists;
mod names;
mod when_entries;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// A rule made of its name and the function that checks a file.
struct Check(&'static str, fn(&SourceFile, &mut Report<'_>));

impl Rule for Check {
    fn id(&self) -> &'static str {
        self.0
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        (self.1)(file, report);
    }
}

/// Every rule of the family by name.
const CHECKS: [Check; 13] = [
    Check(
        "blank-line-before-declaration",
        declarations::blank_line_before,
    ),
    Check(
        "spacing-between-declarations-with-comments",
        declarations::spacing_with_comments,
    ),
    Check(
        "spacing-between-declarations-with-annotations",
        declarations::spacing_with_annotations,
    ),
    Check(
        "blank-line-between-when-conditions",
        when_entries::blank_line_between,
    ),
    Check("no-blank-line-in-list", lists::no_blank_line_in_list),
    Check(
        "no-blank-lines-in-chained-method-calls",
        lists::no_blank_line_in_chain,
    ),
    Check("no-consecutive-comments", comments::no_consecutive),
    Check(
        "no-single-line-block-comment",
        comments::no_single_line_block,
    ),
    Check(
        "block-comment-initial-star-alignment",
        comments::initial_star_alignment,
    ),
    Check("kdoc", kdoc::placement),
    Check("enum-entry-name-case", names::enum_entry_case),
    Check("backing-property-naming", backing::backing_property),
    Check("no-empty-file", names::empty_file),
];

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    CHECKS
        .into_iter()
        .map(|check| -> Box<dyn Rule> { Box::new(check) })
        .collect()
}
