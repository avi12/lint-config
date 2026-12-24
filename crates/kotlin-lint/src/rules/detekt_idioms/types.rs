//! The types a file spells out: what a written type, a literal, a builder call or the declaration
//! a name refers to says. Anything that would need the compiler is `None`.

use tree_sitter::Node;

use super::scopes::{enclosing_class, own_property, resolve};
use super::syntax::{Call, child_of_kind, named_children, navigation, walk};
use crate::source::SourceFile;

/// The families of standard library types the rules tell apart.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Kind {
    String,
    CharSequence,
    List,
    MutableList,
    Set,
    MutableSet,
    Collection,
    Iterable,
    Map,
    MutableMap,
    Array,
    PrimitiveArray,
    Range,
    Sequence,
    /// A number, a boolean or a character.
    Primitive,
}

/// A type the file proves.
#[derive(Clone, Copy)]
pub(super) struct Typed {
    pub(super) kind: Kind,
    pub(super) is_nullable: bool,
}

impl Typed {
    fn non_null(kind: Kind) -> Self {
        Self {
            kind,
            is_nullable: false,
        }
    }
}

fn kind_named(name: &str) -> Option<Kind> {
    Some(match name {
        "String" => Kind::String,
        "CharSequence" => Kind::CharSequence,
        "List" => Kind::List,
        "MutableList" => Kind::MutableList,
        "Set" => Kind::Set,
        "MutableSet" => Kind::MutableSet,
        "Collection" | "MutableCollection" => Kind::Collection,
        "Iterable" => Kind::Iterable,
        "Map" => Kind::Map,
        "MutableMap" => Kind::MutableMap,
        "Array" => Kind::Array,
        "IntArray" | "LongArray" | "ByteArray" | "CharArray" | "ShortArray" | "FloatArray"
        | "DoubleArray" | "BooleanArray" => Kind::PrimitiveArray,
        "IntRange" | "LongRange" | "CharRange" => Kind::Range,
        "Sequence" => Kind::Sequence,
        "Int" | "Long" | "Short" | "Byte" | "Float" | "Double" | "Boolean" | "Char" => {
            Kind::Primitive
        }
        _ => return None,
    })
}

/// Whether the file declares or imports a name of its own that would hide the library's `name`.
pub(super) fn is_shadowed(file: &SourceFile, name: &str) -> bool {
    hides(file, name, false)
}

/// Whether an extension function or an import of the file would take a `receiver.name()` call away
/// from the library; a member of some class only answers for that class.
pub(super) fn is_extended(file: &SourceFile, name: &str) -> bool {
    hides(file, name, true)
}

fn hides(file: &SourceFile, name: &str, is_extension_only: bool) -> bool {
    let mut is_found = false;
    walk(file.root(), &mut |node| {
        let declared = match node.kind() {
            "function_declaration" if is_extension_only => {
                child_of_kind(node, ".").and_then(|_| child_of_kind(node, "identifier"))
            }
            "import" if !file.text_of(node).starts_with("import kotlin.") => {
                named_children(node).last().copied()
            }
            _ if is_extension_only => None,
            "function_declaration"
            | "class_declaration"
            | "object_declaration"
            | "type_alias"
            | "type_parameter" => child_of_kind(node, "identifier"),
            _ => None,
        };
        is_found |= declared.is_some_and(|found| {
            let text = file.text_of(found);
            text.rsplit('.').next() == Some(name)
        });
    });
    is_found
}

/// The type a type node writes, for the standard library's families only.
pub(super) fn written(file: &SourceFile, node: Node<'_>) -> Option<Typed> {
    match node.kind() {
        "nullable_type" => {
            let inner = named_children(node).first().copied()?;
            written(file, inner).map(|typed| Typed {
                is_nullable: true,
                ..typed
            })
        }
        "user_type" => {
            let parts = named_children(node);
            let (name, rest) = parts.split_first()?;
            let is_qualified = rest.iter().any(|part| part.kind() == "identifier");
            let text = file.text_of(*name);
            let kind = kind_named(text)?;
            (!is_qualified && !is_shadowed(file, text)).then(|| Typed::non_null(kind))
        }
        _ => None,
    }
}

/// The type node among the children of a declaration that writes one.
pub(super) fn type_child(node: Node<'_>) -> Option<Node<'_>> {
    named_children(node).into_iter().find(|child| {
        matches!(
            child.kind(),
            "user_type" | "nullable_type" | "function_type"
        )
    })
}

fn builder(name: &str) -> Option<Kind> {
    Some(match name {
        "listOf" | "emptyList" | "listOfNotNull" => Kind::List,
        "mutableListOf" => Kind::MutableList,
        "setOf" | "emptySet" => Kind::Set,
        "mutableSetOf" => Kind::MutableSet,
        "mapOf" | "emptyMap" => Kind::Map,
        "mutableMapOf" => Kind::MutableMap,
        "arrayOf" | "emptyArray" => Kind::Array,
        "sequenceOf" | "emptySequence" => Kind::Sequence,
        _ => return None,
    })
}

/// What a standard library function gives back when called on a receiver of family `on`.
fn transformed(name: &str, on: Kind) -> Option<Kind> {
    let is_sequential = matches!(
        on,
        Kind::List
            | Kind::MutableList
            | Kind::Set
            | Kind::MutableSet
            | Kind::Collection
            | Kind::Iterable
            | Kind::Array
    );
    match (name, on) {
        ("filter" | "filterNot" | "map" | "sorted", Kind::Sequence) => Some(Kind::Sequence),
        ("filter" | "filterNot" | "map" | "sorted", _) if is_sequential => Some(Kind::List),
        ("filter" | "filterNot", Kind::Map) => Some(Kind::Map),
        ("joinToString", _) if is_sequential || on == Kind::Sequence => Some(Kind::String),
        _ => None,
    }
}

fn call_type(file: &SourceFile, node: Node<'_>) -> Option<Typed> {
    let call = Call::read(file, node)?;
    let name = file.text_of(call.callee);
    let Some(receiver) = call.receiver else {
        return (!is_shadowed(file, name)).then(|| builder(name).map(Typed::non_null))?;
    };
    if is_extended(file, name) {
        return None;
    }
    let is_safe = call
        .callee
        .prev_sibling()
        .is_some_and(|access| access.kind() == "?.");
    if is_safe {
        return None;
    }
    if name == "toString" && call.is_bare() {
        return Some(Typed::non_null(Kind::String));
    }
    let on = infer(file, receiver)?;
    if on.is_nullable {
        return None;
    }
    transformed(name, on.kind).map(Typed::non_null)
}

/// The type an expression provably has.
pub(super) fn infer(file: &SourceFile, node: Node<'_>) -> Option<Typed> {
    match node.kind() {
        "string_literal" | "multiline_string_literal" => Some(Typed::non_null(Kind::String)),
        "number_literal" | "float_literal" | "character_literal" => {
            Some(Typed::non_null(Kind::Primitive))
        }
        "identifier" => match file.text_of(node) {
            "null" => None,
            "true" | "false" => Some(Typed::non_null(Kind::Primitive)),
            name => resolve(file, node, name),
        },
        "parenthesized_expression" => infer(file, named_children(node).first().copied()?),
        "call_expression" => call_type(file, node),
        "navigation_expression" => {
            let (receiver, access, member) = navigation(file, node)?;
            if access != "." {
                return None;
            }
            let name = file.text_of(member);
            if receiver.kind() == "this_expression" {
                return own_property(file, enclosing_class(node)?, name)?.0;
            }
            let on = infer(file, receiver)?;
            let is_map = matches!(on.kind, Kind::Map | Kind::MutableMap) && !on.is_nullable;
            let kind = match name {
                "keys" | "entries" => Kind::Set,
                "values" => Kind::Collection,
                _ => return None,
            };
            is_map.then(|| Typed::non_null(kind))
        }
        _ => None,
    }
}
