//! `CanBeNonNullable`: a nullable property that never holds null, or parameter that may not be null.

use std::collections::HashSet;

use tree_sitter::Node;

use super::parameters;
use super::syntax::{
    child_of_kind, code_children, declaration_start, each_sound_node, has_modifier, walk,
};
use super::types::type_child;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Reports what is declared nullable and need not be.
pub(super) struct CanBeNonNullable;

/// The modifiers under which the value can be replaced or is not this declaration's to decide.
const OPEN: [&str; 6] = [
    "open", "override", "abstract", "lateinit", "expect", "actual",
];

/// Whether the node is a literal other than `null`.
fn is_literal(file: &SourceFile, node: Node<'_>) -> bool {
    match node.kind() {
        "number_literal"
        | "float_literal"
        | "character_literal"
        | "string_literal"
        | "multiline_string_literal" => true,
        "unary_expression" => code_children(node)
            .last()
            .is_some_and(|value| matches!(value.kind(), "number_literal" | "float_literal")),
        "identifier" => matches!(file.text_of(node), "true" | "false"),
        _ => false,
    }
}

/// Whether the property stands in a file, a class or an object, not in an interface or a function.
fn is_member(node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| match parent.kind() {
        "source_file" => true,
        "class_body" => parent
            .parent()
            .is_some_and(|owner| child_of_kind(owner, "interface").is_none()),
        _ => false,
    })
}

/// The name of a nullable property initialized with a literal, with whether it is a `var`.
fn literal_nullable<'t>(file: &SourceFile, node: Node<'t>) -> Option<(Node<'t>, bool)> {
    if node.kind() != "property_declaration" || !is_member(node) {
        return None;
    }
    let variable = child_of_kind(node, "variable_declaration")?;
    let children = code_children(node);
    let equals = children.iter().position(|child| child.kind() == "=")?;
    let has_accessor = child_of_kind(node, "getter").is_some()
        || node
            .next_named_sibling()
            .is_some_and(|next| next.kind() == "getter");
    let is_nullable = type_child(variable).is_some_and(|found| found.kind() == "nullable_type");
    let is_open = OPEN.iter().any(|word| has_modifier(file, node, word));
    let is_var = child_of_kind(node, "var").is_some();
    // A `var` seen outside the file can be written there
    let is_reachable = is_var && !has_modifier(file, node, "private");
    let is_fixed = is_literal(file, *children.get(equals + 1)?);
    let name = child_of_kind(variable, "identifier")?;
    (is_nullable && is_fixed && !is_open && !has_accessor && !is_reachable)
        .then_some((name, is_var))
}

/// The names the file assigns to, steps or takes a reference of.
fn written_names(file: &SourceFile) -> HashSet<&str> {
    let mut names = HashSet::new();
    walk(file.root(), &mut |node| {
        let target = match node.kind() {
            "assignment" => node.named_child(0),
            "unary_expression" => {
                let text = file.text_of(node);
                let is_step = ["++", "--"]
                    .iter()
                    .any(|step| text.starts_with(step) || text.ends_with(step));
                is_step.then(|| node.named_child(0)).flatten()
            }
            "callable_reference" => Some(node),
            _ => None,
        };
        if let Some(found) = target {
            let text = file.text_of(found);
            let last = text.rsplit(['.', ':']).next().unwrap_or(text);
            names.insert(last.trim());
        }
    });
    names
}

impl Rule for CanBeNonNullable {
    fn id(&self) -> &'static str {
        "CanBeNonNullable"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let written = written_names(file);
        each_sound_node(file, &mut |node| {
            if let Some((name, is_var)) = literal_nullable(file, node) {
                let text = file.text_of(name);
                if !(is_var && written.contains(text)) {
                    report.report_at(
                        declaration_start(file, node),
                        format!("The nullable variable '{text}' can be made non-nullable."),
                    );
                }
            }
            for name in parameters::never_null(file, node) {
                let text = file.text_of(name);
                report.report_at(
                    name.start_byte(),
                    format!("The nullable parameter '{text}' can be made non-nullable."),
                );
            }
        });
    }
}
