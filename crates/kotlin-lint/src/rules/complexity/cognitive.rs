//! `CognitiveComplexMethod`: a function that is hard to follow, by the Sonar cognitive complexity.

use tree_sitter::Node;

use super::util::{
    Call, all_of_kind, enclosing_function, is_comment, is_misread_call, name_node, plain, walk,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_THRESHOLD: usize = 15;

/// Reports functions whose cognitive complexity reaches `threshold`.
pub(super) struct CognitiveComplexMethod {
    threshold: usize,
}

impl CognitiveComplexMethod {
    pub(super) fn new(config: &Config) -> Self {
        let threshold = config
            .detekt
            .rule("CognitiveComplexMethod")
            .map_or(DEFAULT_THRESHOLD, |rule| {
                rule.usize("threshold", DEFAULT_THRESHOLD)
            });
        Self { threshold }
    }
}

impl Rule for CognitiveComplexMethod {
    fn id(&self) -> &'static str {
        "CognitiveComplexMethod"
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
            let mut counter = Counter {
                file,
                function: file.text_of(name),
                parameters: parameter_count(function),
                total: 0,
                binary_depth: 0,
            };
            counter.visit_children(function, 0);
            if counter.total >= self.threshold {
                report.report_at(
                    name.start_byte(),
                    format!(
                        "The function {} appears to be too complex based on Cognitive \
                         Complexity (complexity: {}). Defined complexity threshold for methods \
                         is set to '{}'",
                        plain(file.text_of(name)),
                        counter.total,
                        self.threshold
                    ),
                );
            }
        }
    }
}

fn parameter_count(function: Node<'_>) -> usize {
    let mut cursor = function.walk();
    let Some(list) = function
        .children(&mut cursor)
        .find(|child| child.kind() == "function_value_parameters")
    else {
        return 0;
    };
    let mut inner = list.walk();
    list.named_children(&mut inner)
        .filter(|child| child.kind() == "parameter")
        .count()
}

/// Adds up the increments of one function: each structure costs one, and a structure inside
/// another costs as many more as it is nested deep.
struct Counter<'f> {
    file: &'f SourceFile,
    function: &'f str,
    parameters: usize,
    total: usize,
    /// How many binary expressions the visit is inside of.
    binary_depth: usize,
}

impl Counter<'_> {
    fn visit_children(&mut self, node: Node<'_>, nesting: usize) {
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.visit(child, nesting);
        }
    }

    fn visit(&mut self, node: Node<'_>, nesting: usize) {
        match node.kind() {
            "if_expression" => self.visit_if(node, nesting, false),
            "when_expression" | "for_statement" | "while_statement" | "do_while_statement"
            | "catch_block" => {
                self.total += 1 + nesting;
                self.visit_children(node, nesting + 1);
            }
            "function_declaration" | "lambda_literal" | "anonymous_function" => {
                self.visit_children(node, nesting + 1);
            }
            "labeled_expression" => {
                let is_jump = node.child(0).is_some_and(|label| {
                    matches!(self.file.text_of(label), "break@" | "continue@")
                });
                self.total += usize::from(is_jump);
                self.visit_children(node, nesting);
            }
            "return_expression" => {
                self.total += usize::from(node.child_by_field_name("label").is_some());
                self.visit_children(node, nesting);
            }
            "call_expression" => self.visit_call(node, nesting),
            "binary_expression" if is_misread_call(self.file, node) => {
                self.visit_call(node, nesting);
            }
            "binary_expression" | "in_expression" | "infix_expression" | "range_expression" => {
                if self.binary_depth == 0 {
                    self.total += self.boolean_sequences(node);
                }
                self.binary_depth += 1;
                self.visit_children(node, nesting);
                self.binary_depth -= 1;
            }
            _ => self.visit_children(node, nesting),
        }
    }

    /// An `if`, an `else if` (which costs no nesting) and the `else` after either.
    fn visit_if(&mut self, node: Node<'_>, nesting: usize, is_else_if: bool) {
        self.total += if is_else_if { 1 } else { 1 + nesting };
        let mut is_after_condition = false;
        let mut is_after_else = false;
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            if is_comment(child) {
                continue;
            }
            let is_condition = node.child_by_field_name("condition") == Some(child);
            if is_condition {
                self.visit(child, nesting);
                continue;
            }
            match child.kind() {
                ")" => is_after_condition = true,
                "else" => is_after_else = true,
                "if_expression" if is_after_else => self.visit_if(child, nesting, true),
                _ if is_after_else => {
                    self.total += 1;
                    self.visit(child, nesting + 1);
                }
                _ if is_after_condition => self.visit(child, nesting + 1),
                _ => {}
            }
        }
    }

    /// A call to the function itself costs one; any call is looked into like other nodes.
    fn visit_call(&mut self, node: Node<'_>, nesting: usize) {
        let call = Call::from_node(node);
        let is_own_call = match call.receiver {
            None => node
                .parent()
                .is_none_or(|parent| parent.kind() != "navigation_expression"),
            Some(receiver) => receiver.kind() == "this_expression",
        };
        let is_recursive = is_own_call
            && call.name_in(self.file) == Some(self.function)
            && call.argument_count() == self.parameters;
        self.total += usize::from(is_recursive);
        self.visit_children(node, nesting);
    }

    /// `a && b && c` costs one, `a && b || c` two: the `&&` and `||` of a whole expression, in
    /// the order they are written, cost one for each run of the same operator.
    fn boolean_sequences(&self, expression: Node<'_>) -> usize {
        let mut operators: Vec<(usize, &str)> = Vec::new();
        walk(expression, |node| {
            if node.kind() == "binary_expression"
                && let Some(operator) = node.child_by_field_name("operator")
            {
                let text = self.file.text_of(operator);
                if matches!(text, "&&" | "||") {
                    operators.push((operator.start_byte(), text));
                }
            }
            true
        });
        operators.sort_unstable();
        let mut runs = 0;
        let mut previous = None;
        for (_, text) in operators {
            runs += usize::from(previous != Some(text));
            previous = Some(text);
        }
        runs
    }
}
