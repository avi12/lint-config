//! ktlint rules about blank lines, spaces, comments and naming leftovers.
//!
//! ktlint also has `discouraged-comment-location`, a deprecated rule that checks nothing any more.

mod backing;
mod comments;
mod declarations;
mod kdoc;
mod lists;
mod names;
mod when_entries;
mod whitespace;

use super::tree_rule::{Check, boxed};
use crate::config::Config;
use crate::rules::Rule;

/// Every rule of the family by name.
const RULES: [(&str, Check); 18] = [
    ("backing-property-naming", backing::check),
    (
        "blank-line-before-declaration",
        declarations::blank_line_before,
    ),
    ("blank-line-between-when-conditions", when_entries::check),
    (
        "block-comment-initial-star-alignment",
        comments::initial_star_alignment,
    ),
    ("enum-entry-name-case", names::enum_entry_case),
    ("kdoc", kdoc::placement),
    (
        "no-blank-line-before-rbrace",
        whitespace::blank_line_before_brace,
    ),
    ("no-blank-line-in-list", lists::no_blank_line_in_list),
    (
        "no-blank-lines-in-chained-method-calls",
        lists::no_blank_line_in_chain,
    ),
    (
        "no-consecutive-blank-lines",
        whitespace::consecutive_blank_lines,
    ),
    ("no-consecutive-comments", comments::no_consecutive),
    ("no-empty-file", names::empty_file),
    (
        "no-empty-first-line-in-class-body",
        whitespace::empty_first_line_of_class,
    ),
    (
        "no-empty-first-line-in-method-block",
        whitespace::empty_first_line_of_block,
    ),
    ("no-multi-spaces", whitespace::multiple_spaces),
    (
        "no-single-line-block-comment",
        comments::no_single_line_block,
    ),
    (
        "spacing-between-declarations-with-annotations",
        declarations::spacing_with_annotations,
    ),
    (
        "spacing-between-declarations-with-comments",
        declarations::spacing_with_comments,
    ),
];

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    boxed(&RULES)
}
