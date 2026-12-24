//! `UnnecessaryLet`: a `let` whose lambda adds nothing over a plain call.
//!
//! Without types, a plain `.let` counts only on a name (`text.let { }`), and "a simple if" only where
//! nothing reads the result.

use tree_sitter::Node;

use crate::finding::Tool;
use crate::rules::approx::scan::{child_of_kind, identifier_of, uses, walk};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Reports by the shape of the call and how often the lambda mentions its parameter.
pub(super) struct UnnecessaryLet;

/// A `receiver.let { ... }` or `receiver?.let { ... }`.
struct LetCall<'tree> {
    is_on_name: bool,
    callee: Node<'tree>,
    is_safe: bool,
    lambda: Node<'tree>,
}

impl<'tree> LetCall<'tree> {
    fn parse(file: &SourceFile, call: Node<'tree>) -> Option<Self> {
        let callee = call
            .child(0)
            .filter(|node| node.kind() == "navigation_expression")?;
        let mut cursor = callee.walk();
        let selector = callee.children(&mut cursor).last()?;
        let lambda = child_of_kind(call, "annotated_lambda")
            .and_then(|outer| child_of_kind(outer, "lambda_literal"))?;
        if file.text_of(selector) != "let" || child_of_kind(call, "value_arguments").is_some() {
            return None;
        }
        let mut dots = callee.walk();
        let is_safe = callee.children(&mut dots).any(|child| child.kind() == "?.");
        let is_on_name = callee
            .child(0)
            .is_some_and(|receiver| receiver.kind() == "identifier");
        Some(Self {
            is_on_name,
            callee: selector,
            is_safe,
            lambda,
        })
    }
}

/// The lambda's parameter as written; `None` when it takes the value apart.
fn parameter_name<'file>(file: &'file SourceFile, lambda: Node<'_>) -> Option<&'file str> {
    let Some(parameters) = child_of_kind(lambda, "lambda_parameters") else {
        return Some("it");
    };
    let declaration = child_of_kind(parameters, "variable_declaration")?;
    identifier_of(declaration).map(|name| file.text_of(name))
}

/// The statements of the lambda.
fn statements(lambda: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = lambda.walk();
    lambda
        .named_children(&mut cursor)
        .filter(|child| child.kind() != "lambda_parameters" && !child.kind().contains("comment"))
        .collect()
}

/// Whether `statement` is a chain of calls that starts at `name`.
fn starts_at(file: &SourceFile, statement: Node<'_>, name: &str) -> bool {
    if file.text_of(statement).contains("::") {
        return false;
    }
    let mut current = statement;
    let mut is_chain = false;
    while matches!(current.kind(), "call_expression" | "navigation_expression") {
        is_chain |= current.kind() == "navigation_expression";
        let Some(first) = current.child(0) else {
            return false;
        };
        current = first;
    }
    is_chain && file.text_of(current) == name
}

/// Whether `call` stands alone in a block that has more after it, so nothing reads its result.
fn is_result_unused(call: Node<'_>) -> bool {
    let Some(parent) = call.parent() else {
        return false;
    };
    parent.kind() == "block"
        || (parent.kind() == "lambda_literal" && call.next_named_sibling().is_some())
}

impl Rule for UnnecessaryLet {
    fn id(&self) -> &'static str {
        "UnnecessaryLet"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        walk(file.root(), &mut |node| {
            if node.kind() != "call_expression" {
                return;
            }
            let Some(found) = LetCall::parse(file, node) else {
                return;
            };
            let Some(name) = parameter_name(file, found.lambda) else {
                return;
            };
            let body = statements(found.lambda);
            let count: usize = body
                .iter()
                .map(|statement| uses(file, statement.byte_range(), name))
                .sum();
            let is_single_call = matches!(body.as_slice(), [only] if starts_at(file, *only, name));
            let message = match (found.is_safe, count) {
                (true, 0) if found.is_on_name && is_result_unused(node) => {
                    "let expression can be replaced with a simple if"
                }
                (true, 1) if is_single_call => "let expression can be omitted",
                (false, 0 | 1) if found.is_on_name => "let expression can be omitted",
                _ => return,
            };
            report.report_at(found.callee.start_byte(), message);
        });
    }
}
