//! Which declaration a name refers to, and the type that declaration writes or proves.

use tree_sitter::Node;

use super::syntax::{child_of_kind, code_children, has_modifier, named_children, walk};
use super::types::{Kind, Typed, infer, type_child, written};
use crate::source::SourceFile;

/// A declaration of the name looked for, with its type when the file tells it.
#[derive(Clone, Copy)]
pub(super) struct Bound(pub(super) Option<Typed>);

/// The type of a declaration that binds a name: its written type, else its initializer's.
fn declared(file: &SourceFile, declaration: Node<'_>) -> Option<Typed> {
    let variable = child_of_kind(declaration, "variable_declaration")?;
    if let Some(node) = type_child(variable) {
        return written(file, node);
    }
    let children = code_children(declaration);
    let equals = children.iter().position(|child| child.kind() == "=")?;
    let value = children.get(equals + 1)?;
    // A name that stands for another would be resolved through it forever
    (value.kind() != "identifier").then(|| infer(file, *value))?
}

fn binds(file: &SourceFile, node: Node<'_>, name: &str) -> bool {
    child_of_kind(node, "identifier").is_some_and(|found| file.text_of(found) == name)
}

/// `Some` when `node` is a property or a parameter that declares `name`; the inner value is its type.
fn binding(file: &SourceFile, node: Node<'_>, name: &str) -> Option<Bound> {
    match node.kind() {
        "property_declaration" => {
            let is_pair = child_of_kind(node, "multi_variable_declaration").is_some_and(|list| {
                named_children(list)
                    .iter()
                    .any(|found| binds(file, *found, name))
            });
            if is_pair {
                return Some(Bound(None));
            }
            child_of_kind(node, "variable_declaration")
                .is_some_and(|found| binds(file, found, name))
                .then(|| Bound(declared(file, node)))
        }
        "parameter" | "class_parameter" => binds(file, node, name)
            .then(|| Bound(type_child(node).and_then(|found| written(file, found)))),
        _ => None,
    }
}

/// The parameter `name` of a function or a primary constructor; a `vararg` is an array.
fn parameter_named(file: &SourceFile, list: Node<'_>, name: &str) -> Option<Bound> {
    let mut is_vararg = false;
    for child in named_children(list) {
        if child.kind() == "parameter_modifiers" {
            is_vararg = file.text_of(child).contains("vararg");
            continue;
        }
        if let Some(found) = binding(file, child, name) {
            let is_array = is_vararg || has_modifier(file, child, "vararg");
            let array = Typed {
                kind: Kind::Array,
                is_nullable: false,
            };
            return Some(if is_array { Bound(Some(array)) } else { found });
        }
        is_vararg = false;
    }
    None
}

/// The property `name` a class declares itself, in its body or its constructor.
pub(super) fn own_property(file: &SourceFile, class: Node<'_>, name: &str) -> Option<Bound> {
    let in_constructor = child_of_kind(class, "primary_constructor")
        .and_then(|found| child_of_kind(found, "class_parameters"))
        .and_then(|list| parameter_named(file, list, name));
    in_constructor.or_else(|| {
        let body = child_of_kind(class, "class_body")
            .or_else(|| child_of_kind(class, "enum_class_body"))?;
        named_children(body)
            .into_iter()
            .filter(|member| member.kind() == "property_declaration")
            .find_map(|member| binding(file, member, name))
    })
}

/// Whether a scope between the use and a member could hand the name to another receiver.
fn hides_members(node: Node<'_>) -> bool {
    let is_extension = node.kind() == "function_declaration"
        && code_children(node).iter().any(|child| child.kind() == ".");
    node.kind() == "lambda_literal" || is_extension
}

/// Whether `scope` binds `name` in a way whose type this file does not tell.
fn binds_unknown(file: &SourceFile, scope: Node<'_>, name: &str) -> bool {
    match scope.kind() {
        "lambda_literal" => {
            let mut is_found = name == "it";
            if let Some(list) = child_of_kind(scope, "lambda_parameters") {
                walk(list, &mut |part| {
                    is_found |= part.kind() == "identifier" && file.text_of(part) == name;
                });
            }
            is_found
        }
        "for_statement"
        | "when_expression"
        | "catch_block"
        | "secondary_constructor"
        | "setter" => {
            let mut is_found = false;
            walk(scope, &mut |part| {
                let is_binder = matches!(
                    part.kind(),
                    "variable_declaration" | "catch_block" | "parameter"
                );
                is_found |= is_binder && binds(file, part, name);
            });
            is_found
        }
        _ => false,
    }
}

/// The type of the declaration the name `name`, used at `node`, refers to.
pub(super) fn resolve(file: &SourceFile, node: Node<'_>, name: &str) -> Option<Typed> {
    let mut is_receiver_possible = false;
    let mut current = node;
    while let Some(parent) = current.parent() {
        is_receiver_possible |= hides_members(parent);
        if binds_unknown(file, parent, name) {
            return None;
        }
        let found = match parent.kind() {
            "block" | "lambda_literal" => named_children(parent)
                .into_iter()
                .filter(|child| child.end_byte() <= current.start_byte())
                .filter_map(|child| binding(file, child, name))
                .next_back(),
            "function_declaration" => child_of_kind(parent, "function_value_parameters")
                .and_then(|list| parameter_named(file, list, name)),
            "class_declaration" | "object_declaration" | "companion_object" | "object_literal" => {
                let member = own_property(file, parent, name);
                // An inherited member of that name would win over anything further out
                let is_inherited = child_of_kind(parent, "delegation_specifiers").is_some();
                let is_unsure = member.map_or(is_inherited, |_| is_receiver_possible);
                if is_unsure {
                    return None;
                }
                member
            }
            "source_file" if !is_receiver_possible => named_children(parent)
                .into_iter()
                .filter(|child| child.kind() == "property_declaration")
                .find_map(|child| binding(file, child, name)),
            _ => None,
        };
        if let Some(Bound(typed)) = found {
            return typed;
        }
        current = parent;
    }
    None
}

/// The closest class or object around `node`.
pub(super) fn enclosing_class(node: Node<'_>) -> Option<Node<'_>> {
    std::iter::successors(node.parent(), Node::parent).find(|parent| {
        matches!(
            parent.kind(),
            "class_declaration" | "object_declaration" | "companion_object" | "object_literal"
        )
    })
}
