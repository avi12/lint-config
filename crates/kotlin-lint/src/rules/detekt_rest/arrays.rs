//! `ArrayPrimitive`: `Array<Int>` and the like, which box what `IntArray` holds plainly.

use super::syntax;
use crate::finding::Tool;
use crate::rules::psi::{self, Kind, Psi, Tree};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const PRIMITIVES: [&str; 8] = [
    "Int", "Double", "Float", "Short", "Byte", "Long", "Char", "Boolean",
];
const ARRAY_OF: &str = "arrayOf";
const EMPTY_ARRAY: &str = "emptyArray";
const MESSAGE: &str =
    "Using an array of a primitive type is inefficient; use the specialized array.";

/// Flags `Array<primitive>` in declared types, and the `arrayOf` calls that make one.
pub(super) struct ArrayPrimitive;

/// Whether the type arguments are exactly one primitive.
fn has_primitive_argument(arguments: Psi<'_>) -> bool {
    let mut projections = arguments
        .children()
        .filter(|child| child.kind() == Kind::TypeProjection);
    let (Some(only), None) = (projections.next(), projections.next()) else {
        return false;
    };
    only.child(Kind::TypeReference)
        .is_some_and(|argument| PRIMITIVES.contains(&argument.text()))
}

/// Whether the type is written `Array<Int>` (or another primitive), as detekt reads its text.
fn is_primitive_array(reference: Psi<'_>) -> bool {
    reference.text().starts_with("Array<")
        && reference
            .child(Kind::NullableType)
            .unwrap_or(reference)
            .child(Kind::UserType)
            .and_then(|user| user.child(Kind::TypeArgumentList))
            .is_some_and(has_primitive_argument)
}

/// Whether the node is part of a written type, the parameters of a function type included.
fn is_type_part(node: Psi<'_>) -> bool {
    match node.kind() {
        Kind::TypeReference
        | Kind::UserType
        | Kind::NullableType
        | Kind::TypeArgumentList
        | Kind::TypeProjection
        | Kind::FunctionType
        | Kind::FunctionTypeReceiver => true,
        Kind::ValueParameterList => node.is_in(Kind::FunctionType),
        Kind::ValueParameter => node
            .parent()
            .is_some_and(|list| list.is_in(Kind::FunctionType)),
        _ => false,
    }
}

/// Whether the type belongs to the declaration of a parameter, property or function.
fn is_declared_type(reference: Psi<'_>) -> bool {
    reference
        .ancestors()
        .find(|above| !is_type_part(*above))
        .is_some_and(|holder| {
            matches!(
                holder.kind(),
                Kind::ValueParameter | Kind::Property | Kind::Fun
            )
        })
}

/// The kinds of literal that each make an array of one primitive.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Literal {
    Integral,
    Double,
    Float,
    Char,
    Boolean,
}

fn literal_of(expression: Psi<'_>) -> Option<Literal> {
    let text = expression.text();
    let is_negated = expression.kind() == Kind::PrefixExpression && text.starts_with('-');
    if expression.kind() != Kind::Constant && !is_negated {
        return None;
    }
    let number = text.trim_start_matches('-');
    if number.starts_with('\'') {
        return Some(Literal::Char);
    }
    if matches!(number, "true" | "false") {
        return Some(Literal::Boolean);
    }
    let is_number = number.starts_with(|first: char| first.is_ascii_digit());
    if !is_number || number.contains(['u', 'U']) {
        return None;
    }
    let is_based = ["0x", "0X", "0b", "0B"]
        .iter()
        .any(|prefix| number.starts_with(prefix));
    if is_based {
        return Some(Literal::Integral);
    }
    if number.ends_with(['f', 'F']) {
        return Some(Literal::Float);
    }
    if number.contains(['.', 'e', 'E']) {
        return Some(Literal::Double);
    }
    Some(Literal::Integral)
}

/// Whether every argument is a literal of one primitive kind.
fn has_literals_of_one_kind(call: Psi<'_>) -> bool {
    let Some(list) = call.child(Kind::ValueArgumentList) else {
        return false;
    };
    let mut kinds = list
        .children()
        .filter(|child| child.kind() == Kind::ValueArgument)
        .map(|argument| {
            argument
                .first_child()
                .filter(|first| first.end() == argument.end())
                .and_then(literal_of)
        });
    let Some(Some(first)) = kinds.next() else {
        return false;
    };
    kinds.all(|kind| kind == Some(first))
}

/// Whether the call that makes an array certainly makes one of a primitive.
fn makes_primitive_array(call: Psi<'_>, name: &str) -> bool {
    if let Some(arguments) = call.child(Kind::TypeArgumentList) {
        return has_primitive_argument(arguments);
    }
    // `kotlin.arrayOf(..)` stands as the selector of a qualified expression
    let expression = call
        .parent()
        .filter(|_| syntax::receiver_of(call).is_some())
        .unwrap_or(call);
    let Some(parent) = expression.parent() else {
        return false;
    };
    let declared = parent.child(Kind::TypeReference);
    if name == EMPTY_ARRAY {
        return parent.kind() == Kind::Property && declared.is_some_and(is_primitive_array);
    }
    // Only where no expected type can widen the element, as `Array<Number>` would
    let is_free = match parent.kind() {
        Kind::Property => declared.is_none(),
        Kind::DotQualifiedExpression => parent.first_child() == Some(expression),
        Kind::LoopRange => true,
        _ => false,
    };
    is_free && has_literals_of_one_kind(call)
}

/// Whether `name` is the standard library's function in this file.
fn is_standard(tree: &Tree, name: &str) -> bool {
    let is_imported_elsewhere = syntax::imports(tree)
        .any(|import| import.name() == Some(name) && !import.path.starts_with("kotlin."));
    !is_imported_elsewhere && !syntax::declares_function(tree, name)
}

/// The name of an `arrayOf` or `emptyArray` call of the standard library.
fn builder_of<'t>(tree: &Tree, call: Psi<'t>) -> Option<&'t str> {
    let name = syntax::callee(call).filter(|name| matches!(*name, ARRAY_OF | EMPTY_ARRAY))?;
    let is_qualified_elsewhere =
        syntax::receiver_of(call).is_some_and(|receiver| receiver.text() != "kotlin");
    (!is_qualified_elsewhere && is_standard(tree, name)).then_some(name)
}

impl Rule for ArrayPrimitive {
    fn id(&self) -> &'static str {
        "ArrayPrimitive"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if !file.text.contains("rray") {
            return;
        }
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        for node in tree.nodes() {
            let is_found = match node.kind() {
                Kind::TypeReference => is_primitive_array(node) && is_declared_type(node),
                Kind::CallExpression => {
                    builder_of(&tree, node).is_some_and(|name| makes_primitive_array(node, name))
                }
                _ => false,
            };
            if is_found {
                report.report_at(node.start(), MESSAGE);
            }
        }
    }
}
