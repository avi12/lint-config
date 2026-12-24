//! Blank lines inside lists and chains of calls.

use tree_sitter::Node;

use super::family::{end_of, is_kdoc};
use crate::rules::Report;
use crate::rules::format::layout::{advance, is_blank, newlines};
use crate::rules::format::walk::each_family;
use crate::source::SourceFile;

/// The lists of the grammar with the words ktlint has for them.
const LISTS: [(&str, &str); 9] = [
    ("delegation_specifiers", "super type list"),
    ("type_arguments", "type argument list"),
    ("type_constraints", "type constraint list"),
    ("type_parameters", "type parameter list"),
    ("value_arguments", "value argument list"),
    ("function_value_parameters", "value parameter list"),
    ("function_type_parameters", "value parameter list"),
    ("class_parameters", "value parameter list"),
    ("lambda_parameters", "value parameter list"),
];

/// The clause whose parentheses are a value parameter list to ktlint and loose children to the grammar.
const CATCH: &str = "catch_block";

fn list_name(node: Node<'_>) -> Option<&'static str> {
    LISTS
        .iter()
        .find(|(kind, _)| *kind == node.kind())
        .map(|(_, name)| *name)
}

/// Whitespace with a blank line between two children of a node.
struct Gap<'t> {
    parent: Node<'t>,
    left: Node<'t>,
    right: Node<'t>,
    start: usize,
    text: &'t str,
}

fn each_blank_gap<'t>(file: &'t SourceFile, visit: &mut impl FnMut(&Gap<'t>)) {
    each_family(file.root(), &mut |parent, children| {
        for pair in children.windows(2) {
            let [left, right] = pair else {
                continue;
            };
            let start = end_of(file, *left);
            let text = file.text.get(start..right.start_byte()).unwrap_or_default();
            if newlines(text) > 1 && is_blank(text) {
                visit(&Gap {
                    parent,
                    left: *left,
                    right: *right,
                    start,
                    text,
                });
            }
        }
    });
}

/// The lists whose elements take the `KDoc` above them, however far above.
const DOCUMENTED: [&str; 2] = ["class_parameters", "function_value_parameters"];

/// Whether the gap parts a `KDoc` from its parameter, which makes it a part of that parameter and not of the list.
fn is_inside_parameter(file: &SourceFile, gap: &Gap<'_>) -> bool {
    let is_after_doc = DOCUMENTED.contains(&gap.parent.kind()) && is_kdoc(file, gap.left);
    is_after_doc && gap.right.kind() != ")"
}

/// `no-blank-line-in-list`: in a list, or right before or after one.
pub(super) fn no_blank_line_in_list(file: &SourceFile, report: &mut Report<'_>) {
    each_blank_gap(file, &mut |gap| {
        if is_inside_parameter(file, gap) {
            return;
        }
        let name = [gap.parent, gap.right, gap.left]
            .into_iter()
            .find_map(list_name)
            .or((gap.parent.kind() == CATCH).then_some("value parameter list"));
        if let Some(name) = name {
            report.report_at(
                advance(&file.text, gap.start, 1),
                format!("Unexpected blank line(s) in {name}"),
            );
        }
    });
}

/// `no-blank-lines-in-chained-method-calls`.
pub(super) fn no_blank_line_in_chain(file: &SourceFile, report: &mut Report<'_>) {
    each_blank_gap(file, &mut |gap| {
        let mut cursor = gap.parent.walk();
        let is_chain = gap.parent.kind() == "navigation_expression"
            && gap
                .parent
                .children(&mut cursor)
                .any(|child| child.kind() == ".");
        let has_empty_line = gap.text.contains("\n\n") || gap.text.contains("\n\r\n");
        if is_chain && has_empty_line {
            report.report_at(advance(&file.text, gap.start, 1), "Needless blank line(s)");
        }
    });
}
