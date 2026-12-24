//! `comment-wrapping` and `kdoc-wrapping`: a comment between code stands on lines of its own.

use crate::rules::Report;

use super::super::psi::{Kind, Psi, Tree};

/// The rule `comment-wrapping`.
pub(in super::super) fn check_block_comments(tree: &Tree, report: &mut Report<'_>) {
    for comment in tree.all(Kind::BlockComment) {
        check_block_comment(comment, report);
    }
}

fn check_block_comment(comment: Psi<'_>, report: &mut Report<'_>) {
    let is_code = |leaf: &Psi<'_>| !leaf.is_newline_space();
    let before = comment
        .leaves_before()
        .find(|leaf| !leaf.is_inline_space())
        .filter(is_code);
    let after = comment
        .leaves_after()
        .find(|leaf| !leaf.is_inline_space())
        .filter(is_code);
    match (before, after) {
        (Some(before), Some(after)) => {
            let is_alone_in_braces =
                before.kind() == Kind::LBrace && after.kind() == Kind::RBrace;
            if comment.has_newline() {
                report.report_at(
                    comment.start(),
                    "A block comment starting on same line as another element and ending on another line before \
                     another element is disallowed",
                );
            } else if !is_alone_in_braces {
                report.report_at(
                    comment.start(),
                    "A block comment in between other elements on the same line is disallowed",
                );
            }
        }
        (Some(_), None) if comment.has_newline() => report.report_at(
            comment.start(),
            "A block comment after any other element on the same line must be separated by a new line",
        ),
        (None, Some(after)) => report.report_at(
            after.start(),
            "A block comment may not be followed by any other element on that same line",
        ),
        _ => {}
    }
}

/// The rule `kdoc-wrapping`.
pub(in super::super) fn check_docs(tree: &Tree, report: &mut Report<'_>) {
    for doc in tree.all(Kind::DocComment) {
        if doc.prev_leaf().is_some_and(|leaf| !leaf.is_newline_space()) {
            report.report_at(
                doc.start(),
                "A KDoc comment after any other element on the same line must be separated by a new line",
            );
        }
        if let Some(next) = doc.next_leaf().filter(|leaf| !leaf.is_newline_space()) {
            report.report_at(
                next.start(),
                "A KDoc comment may not be followed by any other element on that same line",
            );
        }
    }
}
