//! The types one file proves: written ones, and those of literals and library factories.

use super::names::FileNames;
use super::node::{
    arguments, callee, first, initializer, last, name_of, operator, qualified, unwrapped,
};
use super::scope::{member_of, resolve};
use crate::rules::psi::{Kind, Psi};

/// How many names a type is followed through, so that `val a = b; val b = a` ends.
const MAX_HOPS: u8 = 4;

/// The type of `null`.
pub(super) const NOTHING: &str = "Nothing";

pub(super) const SCALARS: [&str; 9] = [
    "String", "Int", "Long", "Double", "Float", "Boolean", "Char", "Byte", "Short",
];

pub(super) const NUMBERS: [&str; 6] = ["Int", "Long", "Double", "Float", "Byte", "Short"];

/// The library types a written name is trusted to mean.
const LIBRARY_TYPES: [&str; 20] = [
    "Any",
    "Unit",
    "CharSequence",
    "Number",
    "List",
    "Set",
    "Map",
    "MutableList",
    "MutableSet",
    "MutableMap",
    "Collection",
    "Iterable",
    "Sequence",
    "Array",
    "IntArray",
    "ArrayList",
    "HashMap",
    "HashSet",
    "LinkedHashMap",
    "LinkedHashSet",
];

/// The stdlib functions that build a value, with the type of what they give.
const FACTORIES: [(&str, &str); 19] = [
    ("listOf", "List"),
    ("emptyList", "List"),
    ("listOfNotNull", "List"),
    ("setOf", "Set"),
    ("emptySet", "Set"),
    ("mapOf", "Map"),
    ("emptyMap", "Map"),
    ("mutableListOf", "MutableList"),
    ("mutableSetOf", "MutableSet"),
    ("mutableMapOf", "MutableMap"),
    ("arrayListOf", "ArrayList"),
    ("hashMapOf", "HashMap"),
    ("hashSetOf", "HashSet"),
    ("linkedMapOf", "LinkedHashMap"),
    ("linkedSetOf", "LinkedHashSet"),
    ("arrayOf", "Array"),
    ("intArrayOf", "IntArray"),
    ("sequenceOf", "Sequence"),
    ("generateSequence", "Sequence"),
];

/// A proven type: the bare name of its class and whether `null` belongs to it.
#[derive(Clone, Copy)]
pub(super) struct Type<'t> {
    pub(super) name: &'t str,
    pub(super) is_nullable: bool,
}

impl<'t> Type<'t> {
    const fn plain(name: &'t str) -> Self {
        Self {
            name,
            is_nullable: false,
        }
    }
}

/// The type a written `TypeReference` names, when the file or the library decides the name.
pub(super) fn written<'t>(names: &FileNames<'t>, reference: Psi<'t>) -> Option<Type<'t>> {
    let mut node = first(reference)?;
    let mut is_nullable = false;
    while node.kind() == Kind::NullableType {
        is_nullable = true;
        node = first(node)?;
    }
    if node.kind() != Kind::UserType {
        return None;
    }
    // A qualified name has the qualifier as a child of its own
    let name = if node.child(Kind::UserType).is_some() {
        let spelled = node.text().split('<').next()?.trim();
        spelled
            .strip_prefix("kotlin.collections.")
            .or_else(|| spelled.strip_prefix("kotlin."))?
    } else {
        node.child(Kind::ReferenceExpression).and_then(name_of)?
    };
    is_known(names, name).then_some(Type { name, is_nullable })
}

fn is_known(names: &FileNames<'_>, name: &str) -> bool {
    let is_declared =
        names.classes.get(name).is_some_and(Option::is_some) && !names.other.contains(name);
    let is_builtin = SCALARS.contains(&name) || LIBRARY_TYPES.contains(&name);
    is_declared || (is_builtin && names.is_library(name))
}

/// The type of a property or a parameter: written, or that of the value it starts with.
pub(super) fn declared<'t>(names: &FileNames<'t>, declaration: Psi<'t>) -> Option<Type<'t>> {
    declared_within(names, declaration, MAX_HOPS)
}

fn declared_within<'t>(names: &FileNames<'t>, declaration: Psi<'t>, hops: u8) -> Option<Type<'t>> {
    let annotation = declaration
        .children()
        .skip_while(|child| child.kind() != Kind::Colon)
        .find(|child| child.kind() == Kind::TypeReference);
    if let Some(reference) = annotation {
        let is_vararg = declaration
            .child(Kind::ModifierList)
            .is_some_and(|list| list.text().contains("vararg"));
        return written(names, reference).filter(|_| !is_vararg);
    }
    if declaration.kind() != Kind::Property {
        return None;
    }
    of_within(names, initializer(declaration)?, hops)
}

/// The type of an expression.
pub(super) fn inferred<'t>(names: &FileNames<'t>, expression: Psi<'t>) -> Option<Type<'t>> {
    of_within(names, expression, MAX_HOPS)
}

fn of_within<'t>(names: &FileNames<'t>, expression: Psi<'t>, hops: u8) -> Option<Type<'t>> {
    let hops = hops.checked_sub(1)?;
    let node = unwrapped(expression);
    match node.kind() {
        Kind::Constant => literal(node.text()),
        Kind::StringTemplate => Some(Type::plain("String")),
        Kind::ReferenceExpression => {
            let declaration = resolve(node, name_of(node)?)?;
            declared_within(names, declaration, hops)
        }
        Kind::ThisExpression => receiver(names, node),
        Kind::CallExpression => call(names, node),
        Kind::DotQualifiedExpression => member(names, node, hops),
        Kind::BinaryExpression => arithmetic(names, node, hops),
        Kind::PostfixExpression if operator(node) == Some(Kind::ExclExcl) => {
            of_within(names, first(node)?, hops).map(|found| Type::plain(found.name))
        }
        _ => None,
    }
}

/// `a + b` and the like between two numbers of one type.
fn arithmetic<'t>(names: &FileNames<'t>, node: Psi<'t>, hops: u8) -> Option<Type<'t>> {
    let is_arithmetic = matches!(
        operator(node),
        Some(Kind::Plus | Kind::Minus | Kind::Mul | Kind::Div | Kind::Perc)
    );
    if !is_arithmetic {
        return None;
    }
    let left = of_within(names, first(node)?, hops)?;
    let right = of_within(names, last(node)?, hops)?;
    let is_same_number = NUMBERS.contains(&left.name) && left.name == right.name;
    let is_non_null = !left.is_nullable && !right.is_nullable;
    (is_same_number && is_non_null).then_some(left)
}

fn literal<'t>(text: &str) -> Option<Type<'t>> {
    if text == "null" {
        return Some(Type {
            name: NOTHING,
            is_nullable: true,
        });
    }
    let is_hex = text.starts_with("0x") || text.starts_with("0X");
    let is_binary = text.starts_with("0b") || text.starts_with("0B");
    let name = if matches!(text, "true" | "false") {
        "Boolean"
    } else if text.starts_with('\'') {
        "Char"
    } else if text.contains(['u', 'U']) {
        return None;
    } else if text.ends_with('L') {
        "Long"
    } else if is_hex || is_binary {
        // A wider one may be a Long
        (text.len() <= "0x7FFFFFF".len()).then_some("Int")?
    } else if text.ends_with(['f', 'F']) {
        "Float"
    } else if text.contains(['.', 'e', 'E']) {
        "Double"
    } else {
        text.replace('_', "").parse::<i32>().ok()?;
        "Int"
    };
    Some(Type::plain(name))
}

/// What `this` is: the extension receiver or the class around it.
fn receiver<'t>(names: &FileNames<'t>, this: Psi<'t>) -> Option<Type<'t>> {
    if this.text() != "this" {
        return None;
    }
    for scope in this.ancestors() {
        match scope.kind() {
            Kind::FunctionLiteral | Kind::PropertyAccessor | Kind::ObjectLiteral => return None,
            Kind::Property if scope.child(Kind::Dot).is_some() => return None,
            Kind::Fun if scope.child(Kind::Dot).is_some() => {
                return written(names, scope.child(Kind::TypeReference)?);
            }
            Kind::Class | Kind::ObjectDeclaration => return name_of(scope).map(Type::plain),
            _ => {}
        }
    }
    None
}

/// A library factory or a constructor of a class of the file.
fn call<'t>(names: &FileNames<'t>, node: Psi<'t>) -> Option<Type<'t>> {
    let name = callee(node)?;
    if let Some((_, built)) = FACTORIES.iter().find(|(factory, _)| *factory == name) {
        return names.is_library(name).then_some(Type::plain(built));
    }
    let class = (*names.classes.get(name)?)?;
    let is_constructed = class.kind() == Kind::Class
        && class.child(Kind::ClassKeyword).is_some()
        && !names.functions.contains_key(name)
        && !names.values.contains(name);
    is_constructed.then_some(Type::plain(name))
}

/// `a.b` where `a` is of a class of the file, and the conversions of the library.
fn member<'t>(names: &FileNames<'t>, node: Psi<'t>, hops: u8) -> Option<Type<'t>> {
    let (target, selector) = qualified(node)?;
    let owner = of_within(names, target, hops)?;
    if owner.is_nullable {
        return None;
    }
    if selector.kind() == Kind::CallExpression {
        let function = callee(selector)?;
        let is_bare = arguments(selector) == 0 && !names.functions.contains_key(function);
        return conversion(function, owner.name).filter(|_| is_bare);
    }
    if let Some(built) = library_property(name_of(selector)?, owner.name) {
        return names.is_library(owner.name).then_some(Type::plain(built));
    }
    let class = (*names.classes.get(owner.name)?)?;
    declared_within(names, member_of(class, name_of(selector)?)?, hops)
}

/// The `length` and `size` of the library's types.
fn library_property<'t>(property: &str, owner: &str) -> Option<&'t str> {
    let is_text = property == "length" && matches!(owner, "String" | "CharSequence");
    let is_counted = property == "size" && matches!(owner, "List" | "Set" | "Map" | "Array");
    (is_text || is_counted).then_some("Int")
}

fn conversion<'t>(function: &str, owner: &str) -> Option<Type<'t>> {
    let is_value = SCALARS.contains(&owner);
    let is_iterable = matches!(owner, "List" | "Set" | "MutableList" | "MutableSet");
    let built = match function {
        "toString" => "String",
        "toMutableList" if is_iterable => "MutableList",
        "toMutableSet" if is_iterable => "MutableSet",
        "toInt" if is_value => "Int",
        "toLong" if is_value => "Long",
        "toDouble" if is_value => "Double",
        "toFloat" if is_value => "Float",
        _ => return None,
    };
    Some(Type::plain(built))
}
