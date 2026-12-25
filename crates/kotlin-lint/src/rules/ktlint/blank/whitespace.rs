//! Blank lines and long spaces that belong nowhere: around braces, in a row, or between two words.

use crate::rules::Report;
use crate::rules::format::layout::{advance, is_space, newlines, run_after, second_line_break};
use crate::rules::psi::{Kind, Psi, Tree};

const LONG: &str = "Unnecessary long whitespace";
const NEEDLESS: &str = "Needless blank line(s)";

fn is_blank_line(node: Psi<'_>) -> bool {
    node.is_space() && newlines(node.text()) > 1
}

/// `no-empty-first-line-in-class-body`.
pub(super) fn empty_first_line_of_class(tree: &Tree, report: &mut Report<'_>) {
    for body in tree.all(Kind::ClassBody) {
        let space = body.first_child().and_then(Psi::next_leaf);
        if let Some(space) = space.filter(|space| is_blank_line(*space)) {
            report.report_at(
                advance(tree.text(), space.start(), 1),
                "Class body should not start with blank line",
            );
        }
    }
}

/// `no-empty-first-line-in-method-block`: any braces inside a function, as deep as they are.
pub(super) fn empty_first_line_of_block(tree: &Tree, report: &mut Report<'_>) {
    for space in tree
        .all(Kind::Whitespace)
        .filter(|space| is_blank_line(*space))
    {
        let is_after_brace = space
            .prev_leaf()
            .is_some_and(|leaf| leaf.kind() == Kind::LBrace);
        let is_checked = is_after_brace
            && !space.is_in(Kind::ClassBody)
            && space.ancestors().any(|above| above.kind() == Kind::Fun);
        if is_checked {
            report.report_at(
                advance(tree.text(), space.start(), 1),
                "First line in a method block should not be empty",
            );
        }
    }
}

/// `no-blank-line-before-rbrace`.
pub(super) fn blank_line_before_brace(tree: &Tree, report: &mut Report<'_>) {
    for space in tree.all(Kind::Whitespace) {
        let is_before_brace = space
            .next_leaf()
            .is_some_and(|leaf| leaf.kind() == Kind::RBrace);
        let second = second_line_break(space.text(), space.start());
        if let Some(second) = second.filter(|_| is_before_brace) {
            report.report_at(second, "Unexpected blank line(s) before \"}\"");
        }
    }
}

/// `no-consecutive-blank-lines`.
pub(super) fn consecutive_blank_lines(tree: &Tree, report: &mut Report<'_>) {
    for space in tree.all(Kind::Whitespace).filter(|space| space.start() > 0) {
        let Some(second) = second_line_break(space.text(), space.start()) else {
            continue;
        };
        // ktlint does not look between the header of a script and its code
        if space.next().is_some_and(|next| next.kind() == Kind::Script) {
            continue;
        }
        if is_before_constructor(space) {
            report.report_at(second, NEEDLESS);
            continue;
        }
        let is_last = space.end() == tree.text().len();
        if is_last || newlines(space.text()) > 2 {
            report.report_at(advance(tree.text(), second, 1), NEEDLESS);
        }
    }
}

/// Whether the space parts the name of a class from its primary constructor.
fn is_before_constructor(space: Psi<'_>) -> bool {
    let is_after_name = space
        .prev_code_leaf()
        .is_some_and(|name| name.kind() == Kind::Identifier && name.is_in(Kind::Class));
    is_after_name
        && space
            .next()
            .is_some_and(|next| next.kind() == Kind::PrimaryConstructor)
}

/// `no-multi-spaces`.
pub(super) fn multiple_spaces(tree: &Tree, report: &mut Report<'_>) {
    for space in tree.all(Kind::Whitespace) {
        let text = space.text();
        if text.find(['\r', '\n']).unwrap_or(text.len()) > 1 {
            report.report_at(space.start() + 1, LONG);
        }
    }
    for doc in tree.all(Kind::DocComment) {
        long_spaces_in_doc(doc, report);
    }
}

/// In a `KDoc` only the spaces after a tag's name and those that end a line stand apart from the text.
fn long_spaces_in_doc(doc: Psi<'_>, report: &mut Report<'_>) {
    let mut offset = doc.start();
    for line in doc.text().split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let has_line_end = body.len() < line.len();
        let content = body
            .trim_start_matches(is_space)
            .trim_start_matches(['/', '*'])
            .trim_start_matches(is_space);
        let tag_width = if content.starts_with('@') {
            content.find(is_space)
        } else {
            None
        };
        let kept = body.trim_end_matches(is_space).len();
        let is_text = kept > 0;
        if let Some(width) = tag_width {
            let after = body.len() - content.len() + width;
            let is_inside = after < kept;
            if is_inside && run_after(body, after).len() > 1 {
                report.report_at(offset + after + 1, LONG);
            }
        }
        if has_line_end && is_text && body.len() - kept > 1 {
            report.report_at(offset + kept + 1, LONG);
        }
        offset += line.len();
    }
}
