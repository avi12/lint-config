//! `wrapping`: the braces of a block that goes over several lines stand alone.

use crate::rules::Report;

use super::super::lines::utf16_length;
use super::super::walk::{has_parameter_list, is_part_of};
use super::{report_missing_after, report_missing_before};
use crate::rules::psi::{Kind, Psi};

/// Checks the braces of a lambda, or of a block that is not the body of one.
pub(super) fn check_block(node: Psi<'_>, max_line_length: usize, report: &mut Report<'_>) {
    let is_literal = node.kind() == Kind::FunctionLiteral;
    if !is_literal && node.is_in(Kind::FunctionLiteral) {
        return;
    }
    let edges = node.child(Kind::LBrace).zip(node.child(Kind::RBrace));
    let Some((lbrace, rbrace)) = edges else {
        return;
    };
    let is_multiline = lbrace.has_newline_to(rbrace);
    if !is_opened_well(node, lbrace) {
        let content = if is_literal {
            node.child(Kind::Block)
        } else {
            Some(node)
        };
        let starts_with_comment =
            content.is_some_and(|block| block.first_leaf().kind() == Kind::EolComment);
        let is_too_long = || line_length(content.unwrap_or(rbrace)) > max_line_length;
        if (is_multiline && !starts_with_comment) || is_too_long() {
            report_missing_after(lbrace, report);
        }
    }
    if is_multiline && !rbrace.starts_line() {
        report_missing_before(rbrace, report);
    }
}

fn is_opened_well(node: Psi<'_>, lbrace: Psi<'_>) -> bool {
    let has_comment_after = lbrace
        .leaves_after()
        .find(|leaf| !leaf.is_inline_space())
        .is_some_and(|leaf| leaf.kind() == Kind::EolComment);
    lbrace.ends_line()
        || has_comment_after
        || has_parameter_list(node)
        || is_part_of(lbrace, Kind::LongStringTemplateEntry)
}

/// The length of all leaves between the line breaks around the start of `node`.
fn line_length(node: Psi<'_>) -> usize {
    let length = |leaf: Psi<'_>| utf16_length(leaf.text());
    let before: usize = node
        .leaves_before()
        .take_while(|leaf| !leaf.is_newline_space())
        .map(length)
        .sum();
    let after: usize = node
        .leaves_from()
        .take_while(|leaf| !leaf.is_newline_space())
        .map(length)
        .sum();
    before + after
}
