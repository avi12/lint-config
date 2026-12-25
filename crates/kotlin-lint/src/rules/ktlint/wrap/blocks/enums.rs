//! `enum-wrapping`: the entries of an enum all on one line, or each on its own.

use crate::rules::Report;

use super::super::walk::{indent_step, is_line_break, line_indent};
use super::statements::is_enum_class;
use crate::rules::format::layout::advance;
use crate::rules::psi::{Kind, Psi, Tree};

/// The rule `enum-wrapping`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let step = indent_step(report.config());
    for class in tree.all(Kind::Class).filter(|class| is_enum_class(*class)) {
        if let Some(body) = class.child(Kind::ClassBody) {
            check_body(body, &step, report);
        }
    }
}

fn check_body(body: Psi<'_>, step: &str, report: &mut Report<'_>) {
    let has_misplaced_comment = is_first_comment_misplaced(body, step);
    if has_misplaced_comment {
        report.report_at(body.start(), "Expected a (single) newline before comment");
    }
    let entries = || {
        body.children()
            .filter(|child| child.kind() == Kind::EnumEntry)
    };
    let is_spread = has_misplaced_comment
        || body.has_newline()
        || entries().any(is_annotated)
        || body.children().any(has_comment);
    if is_spread {
        for entry in entries().filter(|entry| !starts_after_break(*entry)) {
            report.report_at(entry.start(), "Enum entry should start on a separate line");
        }
        check_closing_brace(body, report);
    }
    if let Some(last) = entries().last() {
        check_blank_line_after(last, body, step, report);
    }
}

fn is_first_comment_misplaced(body: Psi<'_>, step: &str) -> bool {
    let Some(first_entry) = body.child(Kind::EnumEntry).map(Psi::first_leaf) else {
        return false;
    };
    body.leaves_from()
        .take_while(|leaf| *leaf != first_entry)
        .find(|leaf| leaf.kind().is_comment())
        .is_some_and(|comment| !is_line_break(comment.prev_leaf(), 1, [line_indent(body), step]))
}

fn is_annotated(entry: Psi<'_>) -> bool {
    entry
        .child(Kind::ModifierList)
        .is_some_and(|modifiers| modifiers.child(Kind::AnnotationEntry).is_some())
}

/// Whether a comment is right in `member`; a doc comment that belongs to no member counts.
fn has_comment(member: Psi<'_>) -> bool {
    let is_comment = member.kind() == Kind::DocComment;
    is_comment || member.children().any(|child| child.kind().is_comment())
}

fn starts_after_break(entry: Psi<'_>) -> bool {
    entry
        .leaves_before()
        .find(|leaf| !leaf.kind().is_comment() && !leaf.is_inline_space())
        .is_none_or(Psi::is_newline_space)
}

fn check_closing_brace(body: Psi<'_>, report: &mut Report<'_>) {
    let Some(closing) = body.child(Kind::RBrace) else {
        return;
    };
    let indent = body.parent().map_or("", line_indent);
    if !is_line_break(closing.prev_leaf(), 1, [indent, ""]) {
        report.report_at(closing.start(), "Expected newline before '}'");
    }
}

fn check_blank_line_after(last: Psi<'_>, body: Psi<'_>, step: &str, report: &mut Report<'_>) {
    let Some(next) = last.after().find(|sibling| !sibling.kind().is_comment()) else {
        return;
    };
    let is_last_member = next
        .next_code()
        .is_some_and(|sibling| sibling.kind() == Kind::RBrace);
    let indent = body.parent().map_or("", line_indent);
    if !is_last_member && !is_line_break(Some(next), 2, [indent, step]) {
        report.report_at(
            advance(next.tree().text(), next.start(), 1),
            "Expected blank line between enum entries and other declaration(s)",
        );
    }
}
