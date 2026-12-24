//! `ObjectLiteralToLambda` and `SafeCast`: an expression with a shorter form.

use tree_sitter::Node;

use super::syntax::{
    child_of_kind, code_children, each_sound_node, has_modifier, is_null, named_children,
    statements,
};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules() -> [Box<dyn Rule>; 2] {
    [Box::new(ObjectLiteralToLambda), Box::new(SafeCast)]
}

/// The members of `Any`, which a lambda has no object to call on.
const OWN_MEMBERS: [&str; 4] = ["hashCode", "toString", "equals", "javaClass"];

/// The name of the single function of the `fun interface` called `name` in this file.
fn lambda_method<'f>(file: &'f SourceFile, name: &str) -> Option<&'f str> {
    let mut found = None;
    each_sound_node(file, &mut |node| {
        let is_match = node.kind() == "class_declaration"
            && child_of_kind(node, "interface").is_some()
            && child_of_kind(node, "identifier").is_some_and(|own| file.text_of(own) == name)
            && child_of_kind(node, "delegation_specifiers").is_none()
            && (child_of_kind(node, "fun").is_some() || has_modifier(file, node, "fun"));
        if !is_match {
            return;
        }
        let members = child_of_kind(node, "class_body").map_or_else(Vec::new, named_children);
        if let [method] = members[..]
            && child_of_kind(method, "type_parameters").is_none()
        {
            found = child_of_kind(method, "identifier").map(|own| file.text_of(own));
        }
    });
    found
}

/// Whether the body needs the object itself: `this`, a member of `Any` or the method's own name.
fn needs_object(file: &SourceFile, node: Node<'_>, method: &str) -> bool {
    match node.kind() {
        "this_expression" => return true,
        "object_literal" => return false,
        "identifier" => {
            let text = file.text_of(node);
            let is_qualified = node
                .prev_sibling()
                .is_some_and(|before| matches!(before.kind(), "." | "?."));
            return !is_qualified && (text == method || OWN_MEMBERS.contains(&text));
        }
        _ => {}
    }
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .any(|child| needs_object(file, child, method))
}

fn is_lambda_in_disguise(file: &SourceFile, literal: Node<'_>) -> bool {
    let specifiers =
        child_of_kind(literal, "delegation_specifiers").map_or_else(Vec::new, named_children);
    let [specifier] = specifiers[..] else {
        return false;
    };
    let Some(name) =
        child_of_kind(specifier, "user_type").and_then(|found| child_of_kind(found, "identifier"))
    else {
        return false;
    };
    let members = child_of_kind(literal, "class_body").map_or_else(Vec::new, named_children);
    let [function] = members[..] else {
        return false;
    };
    let Some(method) = lambda_method(file, file.text_of(name)) else {
        return false;
    };
    function.kind() == "function_declaration"
        && has_modifier(file, function, "override")
        && child_of_kind(function, "identifier").is_some_and(|own| file.text_of(own) == method)
        && child_of_kind(function, "function_body")
            .is_some_and(|body| !needs_object(file, body, method))
}

struct ObjectLiteralToLambda;

impl Rule for ObjectLiteralToLambda {
    fn id(&self) -> &'static str {
        "ObjectLiteralToLambda"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            if node.kind() == "object_literal" && is_lambda_in_disguise(file, node) {
                report.report_at(
                    node.start_byte(),
                    "Report object literals that can be changed to lambdas.",
                );
            }
        });
    }
}

/// The one value a branch of an `if` comes to.
fn branch_value(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() != "block" {
        return Some(node);
    }
    match statements(node)[..] {
        [only] => Some(only),
        _ => None,
    }
}

fn is_cast_by_hand(file: &SourceFile, node: Node<'_>) -> bool {
    let [_, _, condition, _, then, otherwise, last] = code_children(node)[..] else {
        return false;
    };
    if condition.kind() != "is_expression" || otherwise.kind() != "else" {
        return false;
    }
    let [subject, operator, _] = code_children(condition)[..] else {
        return false;
    };
    let (kept, dropped) = if file.text_of(operator) == "!is" {
        (branch_value(last), branch_value(then))
    } else {
        (branch_value(then), branch_value(last))
    };
    subject.kind() == "identifier"
        && kept.is_some_and(|value| {
            value.kind() == "identifier" && file.text_of(value) == file.text_of(subject)
        })
        && dropped.is_some_and(|value| is_null(file, value))
}

struct SafeCast;

impl Rule for SafeCast {
    fn id(&self) -> &'static str {
        "SafeCast"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let is_chained = node
                .parent()
                .is_some_and(|parent| parent.kind() == "if_expression");
            if node.kind() == "if_expression" && !is_chained && is_cast_by_hand(file, node) {
                report.report_at(
                    node.start_byte(),
                    "This cast should be replaced with a safe cast: as?",
                );
            }
        });
    }
}
