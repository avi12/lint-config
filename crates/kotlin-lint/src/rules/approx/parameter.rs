//! `UnusedParameter`: a function parameter its function never mentions.

use tree_sitter::Node;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::approx::names::AllowedNames;
use crate::rules::approx::scan::{
    has_error, has_modifier, identifier_of, is_annotated_with, is_in_interface, uses, walk,
};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_ALLOWED: &str = "ignored|expected";
const EXEMPT_MODIFIERS: [&str; 8] = [
    "override",
    "open",
    "abstract",
    "operator",
    "external",
    "protected",
    "expect",
    "actual",
];

/// Reports parameters of functions that never use them.
pub(super) struct UnusedParameter {
    allowed: AllowedNames,
}

impl UnusedParameter {
    pub(super) fn new(config: &Config) -> Self {
        Self {
            allowed: AllowedNames::from_config(config, "UnusedParameter", DEFAULT_ALLOWED),
        }
    }

    fn check_function(&self, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
        if !is_checked(file, node) {
            return;
        }
        let mut cursor = node.walk();
        let Some(parameters) = node
            .children(&mut cursor)
            .find(|child| child.kind() == "function_value_parameters")
        else {
            return;
        };
        let mut inner = parameters.walk();
        for parameter in parameters.children(&mut inner) {
            if parameter.kind() != "parameter" {
                continue;
            }
            let Some(name) = identifier_of(parameter) else {
                continue;
            };
            let text = file.text_of(name);
            if self.allowed.contains(text) || uses(file, node.byte_range(), text) > 1 {
                continue;
            }
            report.report_at(
                name.start_byte(),
                format!("Function parameter `{text}` is unused."),
            );
        }
    }
}

impl Rule for UnusedParameter {
    fn id(&self) -> &'static str {
        "UnusedParameter"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if has_error(file) {
            return;
        }
        walk(file.root(), &mut |node| {
            if node.kind() == "function_declaration" {
                self.check_function(file, node, report);
            }
        });
    }
}

fn is_checked(file: &SourceFile, node: Node<'_>) -> bool {
    let has_body = {
        let mut cursor = node.walk();
        node.children(&mut cursor)
            .any(|child| child.kind() == "function_body")
    };
    let is_entry_place = node
        .parent()
        .is_some_and(|parent| parent.kind() == "source_file")
        || is_annotated_with(file, node, "JvmStatic");
    let is_main =
        is_entry_place && identifier_of(node).is_some_and(|name| file.text_of(name) == "main");
    has_body
        && !is_main
        && !is_in_interface(node)
        && !EXEMPT_MODIFIERS
            .iter()
            .any(|word| has_modifier(file, node, word))
        && !is_annotated_with(file, node, "UnusedParameter")
}
