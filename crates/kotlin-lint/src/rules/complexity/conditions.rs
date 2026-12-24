//! `ComplexCondition`: an `if`, `while` or `do while` condition with too many parts.

use tree_sitter::Node;

use super::util::{is_binary, is_logical, walk};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_THRESHOLD: usize = 4;

/// Reports conditions that join at least `threshold` parts with `&&` and `||`.
pub(super) struct ComplexCondition {
    threshold: usize,
}

impl ComplexCondition {
    pub(super) fn new(config: &Config) -> Self {
        let threshold = config
            .detekt
            .rule("ComplexCondition")
            .map_or(DEFAULT_THRESHOLD, |rule| {
                rule.usize("threshold", DEFAULT_THRESHOLD)
            });
        Self { threshold }
    }
}

impl Rule for ComplexCondition {
    fn id(&self) -> &'static str {
        "ComplexCondition"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let mut conditions = Vec::new();
        walk(file.root(), |node| {
            if matches!(
                node.kind(),
                "if_expression" | "while_statement" | "do_while_statement"
            ) && let Some(condition) = node.child_by_field_name("condition")
            {
                conditions.push(condition);
            }
            true
        });
        for condition in conditions {
            let Some(count) = parts(file, condition) else {
                continue;
            };
            if count >= self.threshold {
                report.report_at(
                    condition.start_byte(),
                    format!(
                        "This condition is too complex ({count}). Defined complexity threshold \
                         for conditions is set to '{}'",
                        self.threshold
                    ),
                );
            }
        }
    }
}

/// The parts of a condition as detekt counts them; `None` when it has fewer than two binary
/// expressions, which it does not look at.
fn parts(file: &SourceFile, condition: Node<'_>) -> Option<usize> {
    let mut binaries = 0;
    walk(condition, |node| {
        binaries += usize::from(is_binary(node));
        true
    });
    if binaries < 2 {
        return None;
    }
    if condition.kind() == "call_expression" {
        return Some(call_parts(file, condition));
    }
    Some(logical_operators(file, condition) + 1)
}

/// A call holds its parts in its arguments, and the largest argument counts.
fn call_parts(file: &SourceFile, call: Node<'_>) -> usize {
    let mut cursor = call.walk();
    let mut arguments = Vec::new();
    for child in call.children(&mut cursor) {
        match child.kind() {
            "value_arguments" => {
                let mut inner = child.walk();
                arguments.extend(child.named_children(&mut inner));
            }
            "annotated_lambda" => arguments.push(child),
            _ => {}
        }
    }
    arguments
        .into_iter()
        .map(|argument| logical_operators(file, argument) + 1)
        .max()
        .unwrap_or(1)
}

fn logical_operators(file: &SourceFile, node: Node<'_>) -> usize {
    let mut count = 0;
    walk(node, |current| {
        count += usize::from(is_logical(file, current));
        true
    });
    count
}
