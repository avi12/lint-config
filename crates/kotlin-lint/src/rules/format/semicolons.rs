//! `no-semi`: a semicolon the line break after it makes needless, or one glued to what follows.

use tree_sitter::Node;

use super::layout::{Layout, run_after, run_before};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(NoSemi)]
}

struct NoSemi;

impl Rule for NoSemi {
    fn id(&self) -> &'static str {
        "no-semi"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let layout = Layout::new(file);
        for range in layout.code() {
            let code = file.text.get(range.clone()).unwrap_or_default();
            for (index, _) in code.match_indices(';') {
                check_semicolon(file, &layout, range.start + index, report);
            }
        }
    }
}

fn check_semicolon(file: &SourceFile, layout: &Layout<'_>, offset: usize, report: &mut Report<'_>) {
    let after = run_after(&file.text, offset + 1);
    let gap = file.text.get(after.clone()).unwrap_or_default();
    let is_at_end = offset + 1 == file.text.len();
    if gap.is_empty() && !is_at_end {
        let before = run_before(&file.text, offset);
        let is_on_own_line = file.text.get(before).is_some_and(|run| run.contains('\n'));
        if !is_on_own_line {
            report.report_at(offset + 1, "Missing spacing after \";\"");
        }
        return;
    }
    let next = next_code(layout, after.end);
    let is_break_enough = next.is_none() || (gap.contains('\n') && next != Some('{'));
    if is_break_enough && !is_needed(file, layout, offset) {
        report.report_at(offset, "Unnecessary semicolon");
    }
}

/// The first symbol of code at or after `from`, past comments and whitespace.
fn next_code(layout: &Layout<'_>, from: usize) -> Option<char> {
    let mut position = from;
    loop {
        position = run_after(layout.text, position).end;
        match layout.comment_from(position) {
            Some(end) => position = end,
            None => return layout.text.get(position..)?.chars().next(),
        }
    }
}

/// The byte after the last symbol of code before `until`.
fn previous_code_end(layout: &Layout<'_>, until: usize) -> usize {
    let mut position = until;
    loop {
        position = run_before(layout.text, position).start;
        match layout.comment_until(position) {
            Some(start) => position = start,
            None => return position,
        }
    }
}

/// Whether the code before the semicolon needs it: a loop or an `if` without a body, a bare `companion object`, or
/// the end of the entries of an enum class that has more to say.
fn is_needed(file: &SourceFile, layout: &Layout<'_>, offset: usize) -> bool {
    let end = previous_code_end(layout, offset);
    let before = file.text.get(..end).unwrap_or_default();
    if ends_with_word(before, "object") {
        return true;
    }
    is_bodiless(file, end) || closes_enum_entries(file, layout, offset, end)
}

fn ends_with_word(text: &str, word: &str) -> bool {
    text.strip_suffix(word).is_some_and(|rest| {
        !rest
            .chars()
            .next_back()
            .is_some_and(|symbol| symbol.is_alphanumeric() || symbol == '_')
    })
}

/// Whether a `while`, a `for` or an `if` ends at the byte `end` with the `)` of its header.
fn is_bodiless(file: &SourceFile, end: usize) -> bool {
    let Some(last) = end
        .checked_sub(1)
        .and_then(|start| file.root().descendant_for_byte_range(start, end))
    else {
        return false;
    };
    let is_header_end = file.text_of(last) == ")";
    is_header_end
        && last.parent().is_some_and(|parent| {
            matches!(
                parent.kind(),
                "while_statement" | "for_statement" | "if_expression"
            )
        })
}

/// Whether the semicolon at `offset` ends the entries of an enum class and something follows it there.
fn closes_enum_entries(file: &SourceFile, layout: &Layout<'_>, offset: usize, end: usize) -> bool {
    let is_last = next_code(layout, offset + 1) == Some('}');
    if is_last {
        return false;
    }
    let Some(last) = end
        .checked_sub(1)
        .and_then(|start| file.root().descendant_for_byte_range(start, end))
    else {
        return false;
    };
    let mut current = Some(last);
    while let Some(node) = current {
        if node.end_byte() > offset {
            return is_enum_body(node) && !has_member_before(node, offset);
        }
        current = node.parent();
    }
    false
}

fn is_enum_body(node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    node.kind() == "enum_class_body"
        || node
            .children(&mut cursor)
            .any(|child| child.kind() == "enum_entry")
}

/// Whether a member that is no entry stands in the enum `body` before `offset`.
fn has_member_before(body: Node<'_>, offset: usize) -> bool {
    let mut cursor = body.walk();
    body.children(&mut cursor)
        .take_while(|child| child.start_byte() < offset)
        .any(|child| child.kind().ends_with("_declaration"))
}
