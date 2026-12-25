//! Rules about calls, ranges, lambdas and loops that read only the syntax.

use tree_sitter::Node;

use super::catching::qualified_call;
use super::shared::{child_of_kind, code_children, each_node, name_node};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// One rule: its detekt name and the function that finds what it reports in a node.
struct NodeRule {
    id: &'static str,
    visit: fn(&NodeRule, &SourceFile, Node<'_>, &mut Report<'_>),
    limit: usize,
}

impl Rule for NodeRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            (self.visit)(self, file, node, report);
        });
    }
}

fn equals_null(_: &NodeRule, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    let Some((_, selector)) = qualified_call(node) else {
        return;
    };
    let arguments = child_of_kind(node, "value_arguments").map(code_children);
    let is_null = arguments.is_some_and(|items| {
        let values: Vec<_> = items
            .iter()
            .filter(|item| item.kind() == "value_argument")
            .collect();
        values.len() == 1
            && values
                .first()
                .is_some_and(|value| file.text_of(**value) == "null")
    });
    if file.text_of(selector) == "equals" && is_null {
        report.report_at(
            selector.start_byte(),
            "Equality check should be done via `==` instead of `.equals(null)`.",
        );
    }
}

fn explicit_gc(_: &NodeRule, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    // detekt does not see a call that is a statement of a lambda
    let is_in_lambda = node
        .parent()
        .is_some_and(|parent| parent.kind() == "lambda_literal");
    if is_in_lambda {
        return;
    }
    let Some((receiver, selector)) = qualified_call(node) else {
        return;
    };
    let receiver_text = file.text_of(receiver);
    let name = file.text_of(selector);
    let is_system = receiver_text == "System" && matches!(name, "gc" | "runFinalization");
    let is_runtime =
        receiver_text == "Runtime.getRuntime()" && matches!(name, "gc" | "runFinalization");
    if is_system || is_runtime {
        let owner = if is_system {
            "System"
        } else {
            "Runtime.getRuntime()"
        };
        report.report_at(
            selector.start_byte(),
            format!("An explicit call to the Garbage Collector as in {owner} should not be made."),
        );
    }
}

fn explicit_it(_: &NodeRule, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    if node.kind() != "lambda_parameters" {
        return;
    }
    let parameters = code_children(node);
    let declarations: Vec<_> = parameters
        .iter()
        .filter(|child| child.kind() == "variable_declaration")
        .collect();
    let is_it = |declaration: &Node<'_>| {
        name_node(*declaration).is_some_and(|name| file.text_of(name) == "it")
    };
    if !declarations.iter().any(|declaration| is_it(declaration)) {
        return;
    }
    let is_plain = matches!(declarations.as_slice(), [only] if file.text_of(**only) == "it");
    let message = if is_plain {
        "This explicit usage of `it` as the lambda parameter name can be omitted."
    } else {
        "`it` should not be used as name for a lambda parameter."
    };
    let lambda = node
        .parent()
        .map_or(node.start_byte(), |parent| parent.start_byte());
    report.report_at(lambda, message);
}

/// The value of an integer literal.
fn integer(file: &SourceFile, node: Node<'_>) -> Option<i64> {
    if node.kind() != "number_literal" {
        return None;
    }
    let digits = file.text_of(node).replace('_', "");
    let digits = digits.trim_end_matches(['L', 'l']);
    digits.parse().ok()
}

fn invalid_range(_: &NodeRule, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    let children = code_children(node);
    let (Some(low), Some(operator), Some(high)) = (
        children.first().and_then(|bound| integer(file, *bound)),
        children.get(1).map(|part| file.text_of(*part)),
        children.get(2).and_then(|bound| integer(file, *bound)),
    ) else {
        return;
    };
    let is_range = node.kind() == "range_expression" || node.kind() == "infix_expression";
    let is_invalid = match operator {
        ".." => low > high,
        "..<" | "until" => low >= high,
        "downTo" => low < high,
        _ => false,
    };
    if is_range && is_invalid {
        report.report_at(
            node.start_byte(),
            "This loop will never be executed due to its expression.",
        );
    }
}

/// Whether `node` is a `break` or `continue`, which this grammar reads as plain identifiers.
fn is_jump(file: &SourceFile, node: Node<'_>) -> bool {
    let text = file.text_of(node);
    match node.kind() {
        "identifier" => matches!(text, "break" | "continue"),
        "label" => text.starts_with("break@") || text.starts_with("continue@"),
        _ => false,
    }
}

fn count_jumps(file: &SourceFile, node: Node<'_>) -> usize {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .map(|child| {
            let is_inner_scope = matches!(
                child.kind(),
                "for_statement" | "while_statement" | "do_while_statement" | "function_declaration"
            );
            if is_inner_scope {
                0
            } else {
                usize::from(is_jump(file, child)) + count_jumps(file, child)
            }
        })
        .sum()
}

fn loop_jumps(rule: &NodeRule, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    let is_loop = matches!(
        node.kind(),
        "for_statement" | "while_statement" | "do_while_statement"
    );
    if is_loop && count_jumps(file, node) > rule.limit {
        // A label is outside the loop for detekt
        let keyword = code_children(node)
            .into_iter()
            .find(|child| child.kind() != "label");
        report.report_at(
            keyword.unwrap_or(node).start_byte(),
            "The loop contains more than one break or continue statement. The use of multiple jumps makes the code harder to follow.",
        );
    }
}

fn destructuring(rule: &NodeRule, _: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    if node.kind() != "multi_variable_declaration" {
        return;
    }
    let entries = code_children(node)
        .iter()
        .filter(|child| child.kind() == "variable_declaration")
        .count();
    let Some(owner) = node.parent() else {
        return;
    };
    if entries > rule.limit {
        let start = if owner.kind() == "for_statement" {
            node.start_byte()
        } else {
            owner.start_byte()
        };
        report.report_at(
            start,
            "Destructuring declarations with too many entries are hard to read.",
        );
    }
}

/// The names of the calls that build an array, which an annotation writes as `[...]`.
const ARRAY_BUILDERS: [&str; 9] = [
    "arrayOf",
    "booleanArrayOf",
    "byteArrayOf",
    "charArrayOf",
    "doubleArrayOf",
    "floatArrayOf",
    "intArrayOf",
    "longArrayOf",
    "shortArrayOf",
];

fn array_literal(_: &NodeRule, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    if node.kind() != "annotation" {
        return;
    }
    each_node(node, &mut |argument| {
        if argument.kind() != "value_argument" {
            return;
        }
        let value = code_children(argument)
            .into_iter()
            .find(|child| child.kind() == "call_expression");
        let is_builder = value
            .and_then(|call| call.child(0))
            .is_some_and(|callee| ARRAY_BUILDERS.contains(&file.text_of(callee)));
        if is_builder {
            report.report_at(
                argument.start_byte(),
                "Use an array literal [] instead of a call to arrayOf.",
            );
        }
    });
}

fn default_locale(_: &NodeRule, file: &SourceFile, node: Node<'_>, report: &mut Report<'_>) {
    let Some((receiver, selector)) = qualified_call(node) else {
        return;
    };
    if file.text_of(receiver) != "String" || file.text_of(selector) != "format" {
        return;
    }
    let first = child_of_kind(node, "value_arguments").and_then(|list| {
        code_children(list)
            .into_iter()
            .find(|child| child.kind() == "value_argument")
    });
    // detekt takes only a written format string for one
    let is_literal = first.is_some_and(|argument| {
        code_children(argument)
            .first()
            .is_some_and(|value| value.kind().ends_with("string_literal"))
    });
    if is_literal {
        report.report_at(
            node.start_byte(),
            "Implicit default locale used for string formatting.",
        );
    }
}

/// The rules of this module.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let limit = |rule: &str, key: &str, default: usize| {
        config
            .detekt
            .rule(rule)
            .map_or(default, |found| found.usize(key, default))
    };
    let plain = |id, visit, limit| -> Box<dyn Rule> { Box::new(NodeRule { id, visit, limit }) };
    vec![
        plain("EqualsNullCall", equals_null, 0),
        plain("ExplicitGarbageCollectionCall", explicit_gc, 0),
        plain("ExplicitItLambdaParameter", explicit_it, 0),
        plain("InvalidRange", invalid_range, 0),
        plain("UseArrayLiteralsInAnnotations", array_literal, 0),
        plain("ImplicitDefaultLocale", default_locale, 0),
        plain(
            "LoopWithTooManyJumpStatements",
            loop_jumps,
            limit("LoopWithTooManyJumpStatements", "maxJumpCount", 1),
        ),
        plain(
            "DestructuringDeclarationWithTooManyEntries",
            destructuring,
            limit(
                "DestructuringDeclarationWithTooManyEntries",
                "maxDestructuringEntries",
                3,
            ),
        ),
    ]
}
