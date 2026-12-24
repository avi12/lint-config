//! `CyclomaticComplexMethod`: a function with too many paths through it.

use tree_sitter::Node;

use super::util::{Call, all_of_kind, enclosing_function, is_misread_call, name_node, plain, walk};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_THRESHOLD: usize = 15;
const DEFAULT_NESTING_FUNCTIONS: [&str; 9] = [
    "run",
    "let",
    "apply",
    "with",
    "also",
    "use",
    "forEach",
    "isNotNull",
    "ifNull",
];

/// Reports functions whose cyclomatic complexity reaches `threshold`.
pub(super) struct CyclomaticComplexMethod {
    threshold: usize,
    is_ignoring_simple_when_entries: bool,
    is_ignoring_nesting_functions: bool,
    nesting_functions: Vec<String>,
}

impl CyclomaticComplexMethod {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("CyclomaticComplexMethod");
        let flag = |key| rule.as_ref().is_some_and(|rule| rule.bool(key, false));
        let configured: Vec<String> = rule
            .as_ref()
            .map_or_else(Vec::new, |rule| rule.strings("nestingFunctions"))
            .into_iter()
            .map(str::to_owned)
            .collect();
        let nesting_functions = if configured.is_empty() {
            DEFAULT_NESTING_FUNCTIONS.map(str::to_owned).to_vec()
        } else {
            configured
        };
        Self {
            threshold: rule.as_ref().map_or(DEFAULT_THRESHOLD, |rule| {
                rule.usize("threshold", DEFAULT_THRESHOLD)
            }),
            is_ignoring_simple_when_entries: flag("ignoreSimpleWhenEntries"),
            is_ignoring_nesting_functions: flag("ignoreNestingFunctions"),
            nesting_functions,
        }
    }

    fn complexity(&self, file: &SourceFile, function: Node<'_>) -> usize {
        let mut total = 0;
        walk(function, |node| {
            if is_inside_object_literal(function, node) {
                return false;
            }
            total += self.weight(file, node);
            true
        });
        total
    }

    /// What one node adds to the function it is in.
    fn weight(&self, file: &SourceFile, node: Node<'_>) -> usize {
        match node.kind() {
            "function_declaration"
            | "if_expression"
            | "for_statement"
            | "while_statement"
            | "do_while_statement" => 1,
            "identifier" => usize::from(matches!(file.text_of(node), "break" | "continue")),
            "labeled_expression" => usize::from(is_jump_label(file, node)),
            "binary_expression" if is_misread_call(file, node) => {
                usize::from(self.is_counted_call(file, node))
            }
            "binary_expression" => usize::from(is_branching_operator(file, node)),
            "when_expression" => self.when_entries(node),
            "try_expression" => all_of_direct(node, "catch_block"),
            "call_expression" => usize::from(self.is_counted_call(file, node)),
            _ => 0,
        }
    }

    fn when_entries(&self, when: Node<'_>) -> usize {
        let mut cursor = when.walk();
        let entries = when
            .children(&mut cursor)
            .filter(|child| child.kind() == "when_entry");
        if self.is_ignoring_simple_when_entries {
            let blocks = entries.filter(|entry| has_block_body(*entry)).count();
            return blocks.max(1);
        }
        entries.count()
    }

    fn is_counted_call(&self, file: &SourceFile, call: Node<'_>) -> bool {
        if self.is_ignoring_nesting_functions {
            return false;
        }
        let call = Call::from_node(call);
        call.has_trailing_lambda()
            && call
                .name_in(file)
                .is_some_and(|name| self.nesting_functions.iter().any(|nesting| nesting == name))
    }
}

/// `&&`, `||` and `?:` each start another path.
fn is_branching_operator(file: &SourceFile, binary: Node<'_>) -> bool {
    binary
        .child_by_field_name("operator")
        .is_some_and(|operator| matches!(file.text_of(operator), "&&" | "||" | "?:"))
}

/// `break@outer` and `continue@outer`, which the grammar reads as a labeled expression.
fn is_jump_label(file: &SourceFile, labeled: Node<'_>) -> bool {
    labeled
        .child(0)
        .is_some_and(|label| matches!(file.text_of(label), "break@" | "continue@"))
}

fn all_of_direct(node: Node<'_>, kind: &str) -> usize {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .filter(|child| child.kind() == kind)
        .count()
}

fn has_block_body(entry: Node<'_>) -> bool {
    let mut cursor = entry.walk();
    entry
        .named_children(&mut cursor)
        .last()
        .is_some_and(|body| body.kind() == "block")
}

/// A function inside an anonymous object is not measured, and not part of the function around it.
fn is_in_object_literal(function: Node<'_>) -> bool {
    std::iter::successors(function.parent(), Node::parent)
        .any(|parent| parent.kind() == "object_literal")
}

fn is_inside_object_literal(root: Node<'_>, node: Node<'_>) -> bool {
    node.kind() == "function_declaration" && node != root && is_in_object_literal(node)
}

impl Rule for CyclomaticComplexMethod {
    fn id(&self) -> &'static str {
        "CyclomaticComplexMethod"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        for function in all_of_kind(file.root(), "function_declaration") {
            // detekt does not step into a function from the one around it.
            if enclosing_function(function).is_some() || is_in_object_literal(function) {
                continue;
            }
            let Some(name) = name_node(function) else {
                continue;
            };
            let complexity = self.complexity(file, function);
            if complexity >= self.threshold {
                report.report_at(
                    name.start_byte(),
                    format!(
                        "The function {} appears to be too complex based on Cyclomatic \
                         Complexity (complexity: {complexity}). Defined complexity threshold \
                         for methods is set to '{}'",
                        plain(file.text_of(name)),
                        self.threshold
                    ),
                );
            }
        }
    }
}
