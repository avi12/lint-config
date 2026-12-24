//! `RedundantSuspendModifier` and `SuspendFunWithFlowReturnType`, from the function's own text.

use tree_sitter::Node;

use crate::finding::Tool;
use crate::rules::approx::scan::{child_of_kind, has_modifier, uses, walk};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// A function with one of these answers to a contract that may need `suspend`.
const CONTRACT_MODIFIERS: [&str; 6] = [
    "override", "open", "abstract", "operator", "actual", "expect",
];
const FLOW_TYPES: [&str; 5] = [
    "Flow",
    "StateFlow",
    "SharedFlow",
    "MutableStateFlow",
    "MutableSharedFlow",
];

/// Reports a `suspend` function that calls nothing at all; whether a call suspends needs types, so
/// any call keeps the modifier.
pub(super) struct RedundantSuspendModifier;

/// Whether something in `body` could suspend: a call, a loop over an iterator, a delegate, an operator
/// written as a word, or `coroutineContext`.
fn can_suspend(file: &SourceFile, body: Node<'_>) -> bool {
    let mut is_found = uses(file, body.byte_range(), "coroutineContext") > 0;
    walk(body, &mut |node| {
        is_found |= matches!(
            node.kind(),
            "call_expression"
                | "for_statement"
                | "property_delegate"
                | "infix_expression"
                | "binary_expression"
                | "index_expression"
        );
    });
    is_found
}

impl Rule for RedundantSuspendModifier {
    fn id(&self) -> &'static str {
        "RedundantSuspendModifier"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        walk(file.root(), &mut |node| {
            let is_candidate = node.kind() == "function_declaration"
                && has_modifier(file, node, "suspend")
                && !CONTRACT_MODIFIERS
                    .iter()
                    .any(|word| has_modifier(file, node, word));
            let Some(body) = child_of_kind(node, "function_body").filter(|_| is_candidate) else {
                return;
            };
            if can_suspend(file, body) {
                return;
            }
            let Some(modifiers) = child_of_kind(node, "modifiers") else {
                return;
            };
            let mut cursor = modifiers.walk();
            let suspend = modifiers
                .children(&mut cursor)
                .find(|child| file.text_of(*child) == "suspend");
            if let Some(word) = suspend {
                report.report_at(
                    word.start_byte(),
                    "Function has redundant `suspend` modifier.",
                );
            }
        });
    }
}

/// Reports a `suspend` function whose written return type is one of the flow types.
pub(super) struct SuspendFunWithFlowReturnType;

impl Rule for SuspendFunWithFlowReturnType {
    fn id(&self) -> &'static str {
        "SuspendFunWithFlowReturnType"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        walk(file.root(), &mut |node| {
            let is_candidate = node.kind() == "function_declaration"
                && has_modifier(file, node, "suspend")
                && !has_modifier(file, node, "override");
            let Some(parameters) =
                child_of_kind(node, "function_value_parameters").filter(|_| is_candidate)
            else {
                return;
            };
            let Some(returned) = parameters
                .next_named_sibling()
                .filter(|sibling| sibling.kind() == "user_type")
            else {
                return;
            };
            let text = file.text_of(returned);
            let name = text.split('<').next().unwrap_or(text);
            let simple = name.rsplit('.').next().unwrap_or(name);
            if !FLOW_TYPES.contains(&simple) {
                return;
            }
            let word = child_of_kind(node, "modifiers").and_then(|modifiers| {
                let mut cursor = modifiers.walk();
                modifiers
                    .children(&mut cursor)
                    .find(|child| file.text_of(*child) == "suspend")
            });
            if let Some(suspend) = word {
                report.report_at(
                    suspend.start_byte(),
                    "`suspend` function returns Coroutine Flow",
                );
            }
        });
    }
}
