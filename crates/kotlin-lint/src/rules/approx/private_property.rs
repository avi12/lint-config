//! `UnusedPrivateProperty`: private properties, constructor parameters and locals never read.

use tree_sitter::Node;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::approx::names::AllowedNames;
use crate::rules::approx::scan::{
    child_of_kind, has_error, has_modifier, identifier_of, uses, walk,
};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_ALLOWED: &str = "(_|ignored|expected|serialVersionUID)";
const SCOPE_KINDS: [&str; 7] = [
    "function_declaration",
    "anonymous_function",
    "lambda_literal",
    "secondary_constructor",
    "anonymous_initializer",
    "getter",
    "setter",
];
const MEMBER_PARENTS: [&str; 3] = ["class_body", "source_file", "enum_class_body"];
const OPAQUE_CLASS_MODIFIERS: [&str; 6] =
    ["data", "annotation", "expect", "actual", "value", "inline"];

/// Reports private properties, plain constructor parameters and locals that are never used.
pub(super) struct UnusedPrivateProperty {
    allowed: AllowedNames,
}

impl UnusedPrivateProperty {
    pub(super) fn new(config: &Config) -> Self {
        Self {
            allowed: AllowedNames::from_config(config, "UnusedPrivateProperty", DEFAULT_ALLOWED),
        }
    }

    fn check_property(&self, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
        let Some(declaration) = child_of_kind(node, "variable_declaration") else {
            return;
        };
        let Some(name) = identifier_of(declaration) else {
            return;
        };
        let is_member = node
            .parent()
            .is_some_and(|parent| MEMBER_PARENTS.contains(&parent.kind()));
        // A local takes no modifiers: one that has some is a member of a body the grammar misread
        let is_misread_member = !is_member && child_of_kind(node, "modifiers").is_some();
        let range = if is_member || is_misread_member {
            if !has_modifier(file, node, "private") {
                return;
            }
            0..file.text.len()
        } else {
            let Some(scope) = enclosing_scope(node) else {
                return;
            };
            scope.byte_range()
        };
        self.report_if_unused(file, name, range, report);
    }

    fn check_class(&self, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
        let is_opaque = OPAQUE_CLASS_MODIFIERS
            .iter()
            .any(|word| has_modifier(file, node, word))
            || has_modifier(file, node, "enum")
            || node
                .children(&mut node.walk())
                .any(|child| child.kind() == "interface");
        if is_opaque {
            return;
        }
        let Some(constructor) = child_of_kind(node, "primary_constructor") else {
            return;
        };
        let Some(parameters) = child_of_kind(constructor, "class_parameters") else {
            return;
        };
        let mut cursor = parameters.walk();
        for parameter in parameters.children(&mut cursor) {
            if parameter.kind() != "class_parameter" || !is_plain_or_private(file, parameter) {
                continue;
            }
            if let Some(name) = identifier_of(parameter) {
                self.report_if_unused(file, name, node.byte_range(), report);
            }
        }
    }

    fn check_secondary(&self, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
        let Some(parameters) = child_of_kind(node, "function_value_parameters") else {
            return;
        };
        let mut cursor = parameters.walk();
        for parameter in parameters.children(&mut cursor) {
            if parameter.kind() != "parameter" {
                continue;
            }
            if let Some(name) = identifier_of(parameter) {
                self.report_if_unused(file, name, 0..file.text.len(), report);
            }
        }
    }

    fn check_loop(&self, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
        let name = child_of_kind(node, "variable_declaration").and_then(identifier_of);
        if let Some(name) = name {
            // detekt counts a read of the name anywhere in the file, so other declarations of it do not count
            let text = file.text_of(name);
            let is_read = uses(file, 0..file.text.len(), text) > declarations_of(file, text);
            if !is_read && !self.allowed.contains(text) {
                report.report_at(
                    name.start_byte(),
                    format!("Private property `{text}` is unused."),
                );
            }
        }
    }

    fn report_if_unused(
        &self,
        file: &SourceFile,
        name: Node<'_>,
        range: std::ops::Range<usize>,
        report: &mut Report<'_>,
    ) {
        let text = file.text_of(name);
        if self.allowed.contains(text) || uses(file, range, text) > 1 {
            return;
        }
        report.report_at(
            name.start_byte(),
            format!("Private property `{text}` is unused."),
        );
    }
}

impl Rule for UnusedPrivateProperty {
    fn id(&self) -> &'static str {
        "UnusedPrivateProperty"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if has_error(file) {
            return;
        }
        walk(file.root(), &mut |node| match node.kind() {
            "property_declaration" if child_of_kind(node, "property_delegate").is_none() => {
                self.check_property(file, node, report);
            }
            "class_declaration" => self.check_class(file, node, report),
            "secondary_constructor" => self.check_secondary(file, node, report),
            "for_statement" => self.check_loop(file, node, report),
            _ => {}
        });
    }
}

/// How many variables of `file` are declared as `name`.
fn declarations_of(file: &SourceFile, name: &str) -> usize {
    let mut found = 0;
    walk(file.root(), &mut |node| {
        let is_declaration = node.kind() == "variable_declaration"
            && identifier_of(node).is_some_and(|declared| file.text_of(declared) == name);
        found += usize::from(is_declaration);
    });
    found
}

/// A constructor parameter that is not a property, or is a private one.
fn is_plain_or_private(file: &SourceFile, parameter: Node<'_>) -> bool {
    let mut cursor = parameter.walk();
    let is_property = parameter
        .children(&mut cursor)
        .any(|child| matches!(child.kind(), "val" | "var" | "binding_pattern_kind"));
    !is_property || has_modifier(file, parameter, "private")
}

fn enclosing_scope(node: Node<'_>) -> Option<Node<'_>> {
    let mut ancestor = node.parent();
    while let Some(parent) = ancestor {
        if SCOPE_KINDS.contains(&parent.kind()) {
            return Some(parent);
        }
        ancestor = parent.parent();
    }
    None
}
