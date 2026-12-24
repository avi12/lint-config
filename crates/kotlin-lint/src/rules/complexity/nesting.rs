//! `NestedBlockDepth`: a function whose blocks nest too deeply.

use tree_sitter::Node;

use super::util::{
    Call, all_of_kind, enclosing_function, is_comment, is_misread_call, name_node, plain,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_THRESHOLD: usize = 4;

/// Calls with a trailing lambda that count as a level of nesting.
const NESTING_CALLS: [&str; 6] = ["run", "let", "apply", "with", "use", "forEach"];

/// Reports functions where `if`, loops, `when`, `try` and scope calls nest `threshold` deep.
pub(super) struct NestedBlockDepth {
    threshold: usize,
}

impl NestedBlockDepth {
    pub(super) fn new(config: &Config) -> Self {
        let threshold = config
            .detekt
            .rule("NestedBlockDepth")
            .map_or(DEFAULT_THRESHOLD, |rule| {
                rule.usize("threshold", DEFAULT_THRESHOLD)
            });
        Self { threshold }
    }
}

impl Rule for NestedBlockDepth {
    fn id(&self) -> &'static str {
        "NestedBlockDepth"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        for function in all_of_kind(file.root(), "function_declaration") {
            // detekt does not step into a function from the one around it.
            if enclosing_function(function).is_some() {
                continue;
            }
            let Some(name) = name_node(function) else {
                continue;
            };
            let mut deepest = 0;
            descend(file, function, 0, &mut deepest);
            if deepest >= self.threshold {
                report.report_at(
                    name.start_byte(),
                    format!(
                        "Function {} is nested too deeply.",
                        plain(file.text_of(name))
                    ),
                );
            }
        }
    }
}

/// Walks the children of `node` at `depth`, raising `deepest` at each level that opens.
fn descend(file: &SourceFile, node: Node<'_>, depth: usize, deepest: &mut usize) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit(file, child, depth, deepest);
    }
}

fn visit(file: &SourceFile, node: Node<'_>, depth: usize, deepest: &mut usize) {
    if node.kind() == "call_expression" || is_misread_call(file, node) {
        visit_call(file, node, depth, deepest);
        return;
    }
    let opens_level = match node.kind() {
        "if_expression" => !is_branch(node),
        "for_statement" | "while_statement" | "do_while_statement" | "when_expression"
        | "try_expression" => true,
        _ => false,
    };
    let inner = depth + usize::from(opens_level);
    if opens_level {
        *deepest = (*deepest).max(inner);
    }
    descend(file, node, inner, deepest);
}

/// A scope call opens a level for its arguments; any other call is not looked into, only its
/// receiver is.
fn visit_call(file: &SourceFile, call: Node<'_>, depth: usize, deepest: &mut usize) {
    let call = Call::from_node(call);
    if let Some(receiver) = call.receiver {
        visit(file, receiver, depth, deepest);
    }
    let is_scope_call = call
        .name_in(file)
        .is_some_and(|name| NESTING_CALLS.contains(&name));
    if !is_scope_call {
        return;
    }
    let inner = depth + usize::from(call.has_trailing_lambda());
    *deepest = (*deepest).max(inner);
    for argument in call.arguments() {
        visit(file, argument, inner, deepest);
    }
}

/// An `if` that is the whole branch or loop body of another statement, with no braces.
fn is_branch(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let named: Vec<Node<'_>> = {
        let mut cursor = parent.walk();
        parent
            .named_children(&mut cursor)
            .filter(|child| !is_comment(*child))
            .collect()
    };
    match parent.kind() {
        "if_expression" => parent.child_by_field_name("condition") != Some(node),
        "for_statement" | "while_statement" => named.last() == Some(&node),
        "do_while_statement" => named.first() == Some(&node),
        _ => false,
    }
}
