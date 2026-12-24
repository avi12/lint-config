//! `NestedBlockDepth`: a function whose blocks nest too deeply.

use tree_sitter::Node;

use super::util::{all_of_kind, enclosing_function, is_comment, name_node, plain};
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
    if node.kind() == "call_expression" {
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
/// receiver is. The grammar nests `f(x) { }` as a call of a call, which is one call to detekt.
fn visit_call(file: &SourceFile, call: Node<'_>, depth: usize, deepest: &mut usize) {
    let mut layers = vec![call];
    while let Some(callee) = layers.last().and_then(|layer| layer.child(0)) {
        if callee.kind() != "call_expression" {
            break;
        }
        layers.push(callee);
    }
    let Some(callee) = layers.last().and_then(|layer| layer.child(0)) else {
        return;
    };
    let (receiver, name) = match callee.kind() {
        "identifier" => (None, Some(callee)),
        "navigation_expression" => {
            let mut inner = callee.walk();
            let first = callee.children(&mut inner).next();
            let last = callee.named_children(&mut inner).last();
            (first, last.filter(|node| node.kind() == "identifier"))
        }
        _ => (None, None),
    };
    if let Some(receiver) = receiver {
        visit(file, receiver, depth, deepest);
    }
    let is_scope_call = name.is_some_and(|node| NESTING_CALLS.contains(&file.text_of(node)));
    if !is_scope_call {
        return;
    }
    let has_lambda = layers.iter().any(|layer| {
        let mut cursor = layer.walk();
        layer
            .children(&mut cursor)
            .any(|child| child.kind() == "annotated_lambda")
    });
    let inner = depth + usize::from(has_lambda);
    if has_lambda {
        *deepest = (*deepest).max(inner);
    }
    for layer in layers.iter().rev() {
        let mut cursor = layer.walk();
        for child in layer.children(&mut cursor).skip(1) {
            visit(file, child, inner, deepest);
        }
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
