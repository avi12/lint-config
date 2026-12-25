//! `MayBeConst` and `FunctionOnlyReturningConstant`.

use tree_sitter::Node;

use super::shared::{
    child_of_kind, code_children, each_node, has_modifier, is_constant_literal, name_node,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::psi::tree_of;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Whether `node` is a literal, or an expression made only of literals.
fn is_constant(file: &SourceFile, node: Node<'_>) -> bool {
    if node.kind() == "binary_expression" {
        let operands: Vec<_> = code_children(node)
            .into_iter()
            .filter(Node::is_named)
            .collect();
        return !operands.is_empty() && operands.iter().all(|operand| is_constant(file, *operand));
    }
    is_constant_literal(file, node)
}

/// The expression after the `=` of a declaration.
fn initializer(node: Node<'_>) -> Option<Node<'_>> {
    let children = code_children(node);
    let index = children.iter().position(|child| child.kind() == "=")?;
    children.get(index + 1).copied()
}

/// Whether a `val` lives where a constant may: top level, `object` or `companion object`.
fn is_constant_scope(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    match parent.kind() {
        "source_file" => true,
        "class_body" => parent
            .parent()
            .is_some_and(|owner| matches!(owner.kind(), "object_declaration" | "companion_object")),
        _ => false,
    }
}

/// Whether detekt leaves the property named at `offset` alone for an annotation; only `@JvmField` promises a constant.
fn is_excused(file: &SourceFile, offset: usize) -> bool {
    let Some(tree) = tree_of(file) else {
        return false;
    };
    let Some(property) = tree.property_named_at(offset) else {
        return false;
    };
    let mut annotations = property.annotations().peekable();
    annotations.peek().is_some() && !annotations.any(|annotation| annotation.text() == "@JvmField")
}

struct MayBeConst;

impl Rule for MayBeConst {
    fn id(&self) -> &'static str {
        "MayBeConst"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let is_candidate = node.kind() == "property_declaration"
                && is_constant_scope(node)
                && child_of_kind(node, "val").is_some()
                && child_of_kind(node, "getter").is_none();
            let is_excluded = ["const", "override", "lateinit", "actual"]
                .iter()
                .any(|word| has_modifier(file, node, word));
            let value = initializer(node).filter(|value| is_constant(file, *value));
            let name = child_of_kind(node, "variable_declaration").and_then(name_node);
            if let (true, false, Some(_), Some(identifier)) =
                (is_candidate, is_excluded, value, name)
                && !is_excused(file, identifier.start_byte())
            {
                report.report_at(
                    identifier.start_byte(),
                    format!(
                        "{} may be const; consider adding the const modifier.",
                        file.text_of(identifier)
                    ),
                );
            }
        });
    }
}

struct FunctionOnlyReturningConstant {
    excluded: Vec<String>,
}

/// The constant a function gives back and nothing else, if it is that simple.
fn only_constant<'tree>(file: &SourceFile, function: Node<'tree>) -> Option<Node<'tree>> {
    let body = child_of_kind(function, "function_body")?;
    let is_value = |node: Node<'_>| is_constant_literal(file, node) || file.text_of(node) == "null";
    if let Some(value) = initializer(body) {
        return is_value(value).then_some(value);
    }
    let block = child_of_kind(body, "block")?;
    let statements: Vec<_> = code_children(block)
        .into_iter()
        .filter(Node::is_named)
        .collect();
    let [only] = statements.as_slice() else {
        return None;
    };
    let value = code_children(*only)
        .into_iter()
        .find(Node::is_named)
        .filter(|_| only.kind() == "return_expression")?;
    is_value(value).then_some(value)
}

impl Rule for FunctionOnlyReturningConstant {
    fn id(&self) -> &'static str {
        "FunctionOnlyReturningConstant"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            if node.kind() != "function_declaration" {
                return;
            }
            let is_skipped = ["open", "abstract", "override", "actual"]
                .iter()
                .any(|word| has_modifier(file, node, word));
            let in_interface = node
                .parent()
                .and_then(|body| body.parent())
                .is_some_and(|owner| child_of_kind(owner, "interface").is_some());
            let Some(name) = name_node(node) else {
                return;
            };
            let is_excluded = self
                .excluded
                .iter()
                .any(|listed| listed == file.text_of(name));
            let is_reported = !is_skipped && !in_interface && !is_excluded;
            if is_reported && only_constant(file, node).is_some() {
                report.report_at(
                    name.start_byte(),
                    format!(
                        "{} is returning a constant. Prefer declaring a constant instead.",
                        file.text_of(name)
                    ),
                );
            }
        });
    }
}

/// The rules of this module.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let found = config.detekt.rule("FunctionOnlyReturningConstant");
    let excluded = found
        .as_ref()
        .map_or_else(Vec::new, |settings| settings.strings("excludedFunctions"))
        .into_iter()
        .map(str::to_owned)
        .collect();
    vec![
        Box::new(MayBeConst),
        Box::new(FunctionOnlyReturningConstant { excluded }),
    ]
}
