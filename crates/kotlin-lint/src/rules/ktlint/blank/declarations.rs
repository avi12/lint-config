//! The blank lines before and between declarations.

use tree_sitter::Node;

use super::family::{Family, Kind, end_of, is_comment, is_file};
use crate::rules::Report;
use crate::rules::format::layout::{advance, newlines, run_before};
use crate::rules::format::walk::{each_family, is_class_body};
use crate::source::SourceFile;

/// Whether the whitespace `text` opens with an empty line (`\n\n`; a line of spaces is not empty to ktlint).
fn opens_with_blank_line(text: &str) -> bool {
    let mut symbols = text.chars().filter(|symbol| *symbol != '\r');
    symbols.next() == Some('\n') && symbols.next() == Some('\n')
}

/// Whether a blank line stands right before `start` (the start of the file is as good as one).
fn has_blank_line_before(file: &SourceFile, start: usize) -> bool {
    let run = run_before(&file.text, start);
    let gap = file.text.get(run).unwrap_or_default();
    start == 0 || opens_with_blank_line(gap)
}

/// Calls `visit` for every declaration of `file` with its place among its siblings, which is that of the annotations the
/// parser cut off from it when there are some.
fn each_declaration<'t>(
    file: &'t SourceFile,
    visit: &mut impl FnMut(&Family<'_, 't>, usize, Kind),
) {
    each_family(file.root(), &mut |parent, children| {
        let family = Family {
            file,
            parent,
            children,
        };
        for (index, child) in children.iter().enumerate() {
            if let Some(kind) = Kind::from_node(*child) {
                visit(&family, family.head(index), kind);
            }
        }
    });
}

/// `blank-line-before-declaration`.
pub(super) fn blank_line_before(file: &SourceFile, report: &mut Report<'_>) {
    each_declaration(file, &mut |family, index, kind| {
        let is_checked = matches!(
            kind,
            Kind::Class | Kind::Object | Kind::Function | Kind::Property | Kind::Initializer
        );
        if !is_checked || is_let_off(family, index, kind) {
            return;
        }
        let start = family.bound_start(index, kind);
        if !has_blank_line_before(file, start) {
            report.report_at(start, "Expected a blank line for this declaration");
        }
    });
}

/// Whether the declaration at `index` needs no blank line wherever it stands.
fn is_let_off(family: &Family<'_, '_>, index: usize, kind: Kind) -> bool {
    let previous = family.previous_code(index);
    let is_first = previous.is_some_and(|node| is_opening(family.parent, node));
    if is_first {
        return true;
    }
    match kind {
        Kind::Property => {
            let is_member = is_file(family.parent) || is_class_body(family.parent);
            let is_after_property = previous.and_then(Kind::from_node) == Some(Kind::Property);
            family.is_local() || !is_member || is_after_property
        }
        Kind::Function => {
            let is_value = previous.is_some_and(|node| matches!(node.kind(), "=" | "return"))
                && family.parent.kind() != "assignment";
            is_value || family.parent.kind() == "value_argument"
        }
        _ => false,
    }
}

/// Whether `node` is what a body opens with: its brace, or the arrow after the parameters of a lambda.
fn is_opening(parent: Node<'_>, node: Node<'_>) -> bool {
    let is_lambda = parent.kind() == "lambda_literal";
    node.kind() == "{" || (is_lambda && node.kind() == "->")
}

/// `spacing-between-declarations-with-comments`.
pub(super) fn spacing_with_comments(file: &SourceFile, report: &mut Report<'_>) {
    each_declaration(file, &mut |family, index, kind| {
        let has_comment = index
            .checked_sub(1)
            .and_then(|before| family.children.get(before))
            .is_some_and(|before| is_comment(*before));
        let is_after_declaration = family
            .previous_code(index)
            .and_then(Kind::from_node)
            .is_some_and(|previous| previous != Kind::Accessor);
        let is_checked = kind != Kind::Accessor && has_comment && is_after_declaration;
        if !is_checked {
            return;
        }
        let start = family.bound_start(index, kind);
        let is_commented = family
            .children
            .get(index)
            .is_some_and(|node| start < node.start_byte());
        if is_commented && !has_blank_line_before(file, start) {
            report.report_at(
                start,
                "Declarations and declarations with comments should have an empty space between.",
            );
        }
    });
}

/// `spacing-between-declarations-with-annotations`.
pub(super) fn spacing_with_annotations(file: &SourceFile, report: &mut Report<'_>) {
    each_declaration(file, &mut |family, index, kind| {
        let is_checked = family
            .children
            .get(index)
            .is_some_and(|node| is_annotated(file, *node))
            && family
                .previous_code(index)
                .and_then(Kind::from_node)
                .is_some();
        if !is_checked {
            return;
        }
        if let Some(offset) = tight_gap(family, index, family.bound_start(index, kind)) {
            report.report_at(
                offset,
                "Declarations and declarations with annotations should have an empty space between.",
            );
        }
    });
}

/// Whether the declaration has an annotation of its own (`@[A B]` is not one to ktlint).
fn is_annotated(file: &SourceFile, declaration: Node<'_>) -> bool {
    if declaration.kind() == "annotated_expression" {
        return true;
    }
    let mut cursor = declaration.walk();
    let Some(modifiers) = declaration
        .children(&mut cursor)
        .find(|child| child.kind() == "modifiers")
    else {
        return false;
    };
    let mut inner = modifiers.walk();
    modifiers
        .children(&mut inner)
        .any(|child| child.kind() == "annotation" && !file.text_of(child).starts_with("@["))
}

/// One symbol into the first whitespace after the code before the declaration at `index`, when no blank line parts
/// that code from the byte `start`, where the declaration begins.
fn tight_gap(family: &Family<'_, '_>, index: usize, start: usize) -> Option<usize> {
    let before = family.children.get(..index)?;
    let code = before.iter().rposition(|child| !is_comment(*child))?;
    let mut end = end_of(family.file, *before.get(code)?);
    let mut first_space = None;
    for node in family.children.get(code + 1..=index)? {
        let gap = family.gap(end, node.start_byte());
        if end < start && newlines(gap) > 1 {
            return None;
        }
        let after_semicolon = gap.rfind(';').map_or(0, |semicolon| semicolon + 1);
        if first_space.is_none() && after_semicolon < gap.len() {
            first_space = Some(end + after_semicolon);
        }
        end = end_of(family.file, *node);
    }
    first_space.map(|space| advance(&family.file.text, space, 1))
}
