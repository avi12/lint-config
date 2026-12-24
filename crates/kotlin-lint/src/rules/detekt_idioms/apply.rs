//! `UnnecessaryApply`: an `apply` block that only touches one member and whose result is dropped.

use tree_sitter::Node;

use super::scopes::enclosing_class;
use super::syntax::{
    Call, child_of_kind, code_children, each_sound_node, named_children, navigation, statements,
};
use super::types::{is_extended, type_child};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Reports `x.apply { member() }` written as a statement.
pub(super) struct UnnecessaryApply;

/// Whether the node is a statement of a function, initializer or loop body, whose value is dropped.
fn is_statement(node: Node<'_>) -> bool {
    node.parent()
        .filter(|parent| parent.kind() == "block")
        .and_then(|block| block.parent())
        .is_some_and(|owner| {
            matches!(
                owner.kind(),
                "function_body" | "anonymous_initializer" | "for_statement" | "while_statement"
            )
        })
}

/// The name a call without a receiver calls: a constructor, when a class has that name.
fn plain_callee<'f>(file: &'f SourceFile, node: Node<'_>) -> Option<&'f str> {
    let call = Call::read(file, node)?;
    call.receiver.is_none().then(|| file.text_of(call.callee))
}

/// The class a parameter or property declaration writes or constructs.
fn class_of_declaration<'f>(
    file: &'f SourceFile,
    item: Node<'_>,
    declaration: Node<'_>,
) -> Option<&'f str> {
    let Some(written) = type_child(declaration) else {
        return plain_callee(file, named_children(item).last().copied()?);
    };
    let plain = if written.kind() == "nullable_type" {
        named_children(written).first().copied()?
    } else {
        written
    };
    child_of_kind(plain, "identifier").map(|own| file.text_of(own))
}

/// The declaration among the items of `scope` that binds `name`, with its item.
fn declaration_of<'t>(
    file: &SourceFile,
    scope: Node<'t>,
    name: &str,
) -> Option<(Node<'t>, Node<'t>)> {
    named_children(scope).into_iter().find_map(|item| {
        let declaration = match item.kind() {
            "parameter" => item,
            "property_declaration" => child_of_kind(item, "variable_declaration")?,
            _ => return None,
        };
        let own = child_of_kind(declaration, "identifier")?;
        (file.text_of(own) == name).then_some((item, declaration))
    })
}

/// The class name the receiver of `apply` is written to have: `Box()` or `box: Box`.
fn class_of<'f>(file: &'f SourceFile, receiver: Node<'_>) -> Option<&'f str> {
    if receiver.kind() != "identifier" {
        return plain_callee(file, receiver);
    }
    let name = file.text_of(receiver);
    let (item, declaration) = std::iter::successors(receiver.parent(), Node::parent)
        .filter_map(|parent| match parent.kind() {
            "function_declaration" => child_of_kind(parent, "function_value_parameters"),
            "block" | "class_body" | "source_file" => Some(parent),
            _ => None,
        })
        .find_map(|scope| declaration_of(file, scope, name))?;
    class_of_declaration(file, item, declaration)
}

/// The name a member of a class declares, unless it is an extension or a plain parameter.
fn member_name<'f>(file: &'f SourceFile, member: Node<'_>) -> Option<&'f str> {
    let is_extension = code_children(member).iter().any(|part| part.kind() == ".");
    let is_property_parameter = member.kind() == "class_parameter"
        && child_of_kind(member, "val")
            .or_else(|| child_of_kind(member, "var"))
            .is_some();
    let declaration = match member.kind() {
        "property_declaration" => child_of_kind(member, "variable_declaration"),
        "function_declaration" if !is_extension => Some(member),
        _ => is_property_parameter.then_some(member),
    }?;
    child_of_kind(declaration, "identifier").map(|own| file.text_of(own))
}

/// The names of the members the class called `name` declares in this file.
fn members_of<'f>(file: &'f SourceFile, name: &str) -> Vec<&'f str> {
    let mut found = Vec::new();
    each_sound_node(file, &mut |node| {
        let is_match = node.kind() == "class_declaration"
            && enclosing_class(node).is_none()
            && child_of_kind(node, "identifier").is_some_and(|own| file.text_of(own) == name);
        if !is_match {
            return;
        }
        let parameters = child_of_kind(node, "primary_constructor")
            .and_then(|own| child_of_kind(own, "class_parameters"))
            .map_or_else(Vec::new, named_children);
        let body = child_of_kind(node, "class_body").map_or_else(Vec::new, named_children);
        found.extend(
            parameters
                .into_iter()
                .chain(body)
                .filter_map(|member| member_name(file, member)),
        );
    });
    found
}

/// Whether the expression starts at a member of the object: `member..`, or `this.member..`.
fn starts_at_member(file: &SourceFile, node: Node<'_>, members: &[&str]) -> bool {
    let starts_first = || {
        named_children(node)
            .first()
            .is_some_and(|first| starts_at_member(file, *first, members))
    };
    match node.kind() {
        "identifier" => members.contains(&file.text_of(node)),
        "navigation_expression" => {
            navigation(file, node).is_some_and(|(receiver, access, member)| {
                if receiver.kind() == "this_expression" {
                    return file.text_of(receiver) == "this"
                        && members.contains(&file.text_of(member));
                }
                access == "." && starts_at_member(file, receiver, members)
            })
        }
        "call_expression" | "index_expression" => starts_first(),
        "unary_expression" => file.text_of(node).ends_with("!!") && starts_first(),
        _ => false,
    }
}

fn is_one_member_access(file: &SourceFile, lambda: Node<'_>, members: &[&str]) -> bool {
    let [only] = statements(lambda)[..] else {
        return false;
    };
    let target = if only.kind() == "assignment" {
        named_children(only).first().copied()
    } else {
        Some(only)
    };
    target.is_some_and(|found| starts_at_member(file, found, members))
}

impl Rule for UnnecessaryApply {
    fn id(&self) -> &'static str {
        "UnnecessaryApply"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            if !is_statement(node) {
                return;
            }
            let Some(call) = Call::read(file, node) else {
                return;
            };
            if file.text_of(call.callee) != "apply" {
                return;
            }
            let (Some(receiver), Some(lambda)) = (call.receiver, call.any_lambda()) else {
                return;
            };
            let Some(class) = class_of(file, receiver) else {
                return;
            };
            if is_extended(file, "apply")
                || !is_one_member_access(file, lambda, &members_of(file, class))
            {
                return;
            }
            let is_safe = call
                .callee
                .prev_sibling()
                .is_some_and(|access| access.kind() == "?.");
            let message = if is_safe {
                "apply can be replaced with let or an if"
            } else {
                "apply expression can be omitted"
            };
            report.report_at(call.callee.start_byte(), message);
        });
    }
}
