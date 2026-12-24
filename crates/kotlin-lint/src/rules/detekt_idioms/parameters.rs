//! The parameters of `CanBeNonNullable`: the body fails on null, or does nothing for it.

use tree_sitter::Node;

use super::syntax::{
    Call, argument_value, child_of_kind, code_children, function_body, has_modifier,
    named_children, navigation, null_comparison, statements,
};
use super::types::{is_shadowed, type_child};
use crate::source::SourceFile;

/// Whether the call is `requireNotNull(name)` or `checkNotNull(name)`, or passes on a demand.
fn call_demands(file: &SourceFile, node: Node<'_>, name: &str) -> bool {
    let Some(call) = Call::read(file, node) else {
        return false;
    };
    let callee = file.text_of(call.callee);
    let values: Vec<_> = call
        .arguments
        .iter()
        .filter_map(|argument| argument_value(*argument))
        .collect();
    let is_guard = call.receiver.is_none()
        && matches!(callee, "requireNotNull" | "checkNotNull")
        && values
            .first()
            .is_some_and(|value| file.text_of(*value) == name)
        && !is_shadowed(file, callee);
    is_guard
        || call
            .receiver
            .into_iter()
            .chain(values)
            .any(|part| always_demands(file, part, name))
}

/// Whether evaluating `node` always fails when `name` is null: a `!!`, `requireNotNull` or
/// `checkNotNull` that no branch, lambda or short circuit stands in front of.
fn always_demands(file: &SourceFile, node: Node<'_>, name: &str) -> bool {
    let demands = |child: Node<'_>| always_demands(file, child, name);
    match node.kind() {
        "unary_expression" => node.named_child(0).is_some_and(|operand| {
            let is_asserted = file.text_of(node).ends_with("!!") && file.text_of(operand) == name;
            is_asserted || demands(operand)
        }),
        "call_expression" => call_demands(file, node, name),
        "binary_expression" => {
            let is_short = code_children(node)
                .get(1)
                .is_some_and(|operator| matches!(file.text_of(*operator), "&&" | "||" | "?:"));
            let sides = named_children(node);
            let taken = if is_short { 1 } else { sides.len() };
            sides.into_iter().take(taken).any(demands)
        }
        "navigation_expression" => {
            navigation(file, node).is_some_and(|(receiver, _, _)| demands(receiver))
        }
        "property_declaration"
        | "return_expression"
        | "assignment"
        | "parenthesized_expression" => named_children(node).into_iter().any(demands),
        _ => false,
    }
}

/// Whether the chain starts with `name?.`.
fn is_safe_chain(file: &SourceFile, node: Node<'_>, name: &str) -> bool {
    if let Some((receiver, access, _)) = navigation(file, node) {
        let is_first = file.text_of(receiver) == name && access == "?.";
        return is_first || is_safe_chain(file, receiver, name);
    }
    matches!(node.kind(), "call_expression" | "assignment")
        && node
            .named_child(0)
            .is_some_and(|first| is_safe_chain(file, first, name))
}

/// The condition and the single branch of an `if` without `else`.
fn lone_if(node: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    if node.kind() != "if_expression" {
        return None;
    }
    match code_children(node)[..] {
        [_, _, condition, _, branch] => Some((condition, branch)),
        _ => None,
    }
}

fn compares(file: &SourceFile, condition: Node<'_>, name: &str, with: &str) -> bool {
    null_comparison(file, condition)
        .is_some_and(|(value, operator)| file.text_of(value) == name && operator == with)
}

/// Whether a block body does nothing at all when `name` is null.
fn skips_null(file: &SourceFile, body: &[Node<'_>], name: &str) -> bool {
    let is_guard_return =
        body.first()
            .and_then(|first| lone_if(*first))
            .is_some_and(|(condition, branch)| {
                let is_bare = file.text_of(branch).trim_matches(['{', '}']).trim() == "return";
                is_bare && compares(file, condition, name, "==")
            });
    if is_guard_return {
        return true;
    }
    let [only] = body else {
        return false;
    };
    lone_if(*only).is_some_and(|(condition, branch)| {
        branch.kind() == "block" && compares(file, condition, name, "!=")
    }) || is_safe_chain(file, *only, name)
}

/// The names of the nullable parameters of the function at `node` that may as well not be nullable.
pub(super) fn never_null<'t>(file: &SourceFile, node: Node<'t>) -> Vec<Node<'t>> {
    if node.kind() != "function_declaration" || has_modifier(file, node, "override") {
        return Vec::new();
    }
    let Some((body, is_block)) = function_body(node) else {
        return Vec::new();
    };
    let lines = if is_block {
        statements(body)
    } else {
        vec![body]
    };
    child_of_kind(node, "function_value_parameters")
        .map_or_else(Vec::new, named_children)
        .into_iter()
        .filter(|parameter| {
            parameter.kind() == "parameter"
                && type_child(*parameter).is_some_and(|found| found.kind() == "nullable_type")
        })
        .filter_map(|parameter| child_of_kind(parameter, "identifier"))
        .filter(|name| {
            let text = file.text_of(*name);
            lines.iter().any(|line| always_demands(file, *line, text))
                || (is_block && skips_null(file, &lines, text))
        })
        .collect()
}
