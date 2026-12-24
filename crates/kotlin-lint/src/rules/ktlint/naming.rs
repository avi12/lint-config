//! ktlint's `class-naming`, `function-naming` and `property-naming`.

use super::tree_rule::{Check, boxed};
use crate::config::Config;
use crate::pattern::Pattern;
use crate::rules::psi::{Kind, Psi, Tree};
use crate::rules::{Report, Rule};

const PASCAL: &str = "[A-Z][A-Za-z\\d]*";
const CAMEL: &str = "[a-z][A-Za-z0-9]*";
const TEST_NAME: &str = "(`.*`)|([a-z][A-Za-z\\d_]*)";
/// The constant Java's serialization looks for by this very name.
const SERIAL_VERSION: &str = "serialVersionUID";
/// The setting that names the annotations whose functions may have any name.
const IGNORED_ANNOTATIONS: &str = "ktlint_function_naming_ignore_when_annotated_with";
/// The setting that picks one of the `CONSTANT_STYLES`.
const CONSTANT_SETTING: &str = "ktlint_property_naming_constant_naming";
/// The styles of constants by their value in `.editorconfig` (the default first), each with its pattern and its name in
/// the message.
const CONSTANT_STYLES: [(&str, &str, &str); 2] = [
    (
        "screaming_snake_case",
        "[A-Z][_A-Z0-9]*",
        "screaming snake case",
    ),
    ("pascal_case", "[A-Z][a-zA-Z0-9]*", "pascal case"),
];
/// The libraries whose import lets the functions of a file have test names.
const TEST_LIBRARIES: [&str; 5] = [
    "io.kotest",
    "junit.framework",
    "kotlin.test",
    "org.junit",
    "org.testng",
];
/// The library whose import lets the classes of a file have names in backticks.
const CLASS_TEST_LIBRARY: &str = "org.junit.jupiter.api";

/// The keywords of Kotlin, hard and soft: ktlint has no opinion on a name that is one.
const KEYWORDS: [&str; 77] = [
    "package",
    "as",
    "typealias",
    "class",
    "this",
    "super",
    "val",
    "var",
    "fun",
    "for",
    "null",
    "true",
    "false",
    "is",
    "in",
    "throw",
    "return",
    "break",
    "continue",
    "object",
    "if",
    "try",
    "else",
    "while",
    "do",
    "when",
    "interface",
    "typeof",
    "file",
    "field",
    "property",
    "receiver",
    "param",
    "setparam",
    "delegate",
    "import",
    "where",
    "by",
    "get",
    "set",
    "abstract",
    "enum",
    "open",
    "inner",
    "override",
    "private",
    "public",
    "internal",
    "protected",
    "catch",
    "out",
    "vararg",
    "reified",
    "companion",
    "sealed",
    "finally",
    "final",
    "lateinit",
    "data",
    "value",
    "inline",
    "noinline",
    "tailrec",
    "external",
    "annotation",
    "crossinline",
    "const",
    "operator",
    "infix",
    "suspend",
    "expect",
    "actual",
    "init",
    "constructor",
    "dynamic",
    "context",
    "all",
];

/// Every rule of the family by name.
const RULES: [(&str, Check); 3] = [
    ("class-naming", class_naming),
    ("function-naming", function_naming),
    ("property-naming", property_naming),
];

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    boxed(&RULES)
}

fn is_keyword(name: &str) -> bool {
    KEYWORDS.contains(&name.trim_matches('`'))
}

/// Whether the file imports something whose path starts like one of `libraries`.
fn has_import_of(tree: &Tree, libraries: &[&str]) -> bool {
    tree.all(Kind::ImportDirective)
        .filter_map(|import| import.child(Kind::DotQualifiedExpression))
        .any(|path| {
            libraries
                .iter()
                .any(|library| path.text().starts_with(library))
        })
}

fn has_modifier(declaration: Psi<'_>, word: &str) -> bool {
    declaration
        .child(Kind::ModifierList)
        .is_some_and(|list| list.children().any(|modifier| modifier.text() == word))
}

fn class_naming(tree: &Tree, report: &mut Report<'_>) {
    let pascal = Pattern::of_any_alphabet(PASCAL);
    let allows_backticks = has_import_of(tree, &[CLASS_TEST_LIBRARY]);
    let is_class = |kind| matches!(kind, Kind::Class | Kind::ObjectDeclaration);
    for name in tree
        .nodes()
        .filter(|node| is_class(node.kind()))
        .filter_map(|class| class.child(Kind::Identifier))
    {
        let text = name.text();
        let is_test_name = allows_backticks && text.starts_with('`');
        if !pascal.matches_whole(text) && !is_test_name && !is_keyword(text) {
            report.report_at(
                name.start(),
                "Class or object name should start with an uppercase letter and use camel case",
            );
        }
    }
}

fn function_naming(tree: &Tree, report: &mut Report<'_>) {
    let is_test = has_import_of(tree, &TEST_LIBRARIES);
    let allowed = Pattern::of_any_alphabet(if is_test { TEST_NAME } else { CAMEL });
    let ignored = report.config().editorconfig.get(IGNORED_ANNOTATIONS);
    for function in tree.all(Kind::Fun) {
        let Some(name) = function.child(Kind::Identifier) else {
            continue;
        };
        let text = name.text();
        let is_allowed = allowed.matches_whole(text)
            || is_keyword(text)
            || has_modifier(function, "override")
            || is_factory(function, text.trim_matches('`'))
            || ignored.is_some_and(|names| is_annotated(function, names));
        if !is_allowed {
            report.report_at(
                name.start(),
                "Function name should start with a lowercase letter (except factory methods) and use camel case",
            );
        }
    }
}

/// Whether the function `name` is named after what it returns, by its written type or else by the call it is.
fn is_factory(function: Psi<'_>, name: &str) -> bool {
    let return_type = function
        .children()
        .skip_while(|child| child.kind() != Kind::Colon)
        .find(|child| child.kind() == Kind::TypeReference);
    let maker = match return_type {
        Some(reference) => reference.child(Kind::UserType),
        None => function.child(Kind::CallExpression),
    };
    maker
        .and_then(|node| node.child(Kind::ReferenceExpression))
        .is_some_and(|reference| reference.text() == name)
}

/// Whether the function has an annotation of the comma-separated `names` (lowercase, as the config keeps them).
fn is_annotated(function: Psi<'_>, names: &str) -> bool {
    let Some(modifiers) = function.child(Kind::ModifierList) else {
        return false;
    };
    let entries = modifiers.children().flat_map(|child| {
        let is_group = child.kind() == Kind::Annotation;
        std::iter::once(child).chain(is_group.then(|| child.children()).into_iter().flatten())
    });
    entries
        .filter(|entry| entry.kind() == Kind::AnnotationEntry)
        .filter_map(annotation_name)
        .any(|name| {
            names
                .split(',')
                .any(|wanted| wanted.trim() == name.to_lowercase())
        })
}

fn annotation_name(entry: Psi<'_>) -> Option<&str> {
    entry
        .child(Kind::ConstructorCallee)?
        .child(Kind::TypeReference)?
        .child(Kind::UserType)?
        .child(Kind::ReferenceExpression)
        .map(Psi::text)
}

fn property_naming(tree: &Tree, report: &mut Report<'_>) {
    let camel = Pattern::of_any_alphabet(CAMEL);
    let wanted = report.config().editorconfig.get(CONSTANT_SETTING);
    let [default, ..] = CONSTANT_STYLES;
    let (_, source, style) = CONSTANT_STYLES
        .into_iter()
        .find(|(name, ..)| Some(*name) == wanted)
        .unwrap_or(default);
    let constant = Pattern::of_any_alphabet(source);
    for property in tree.all(Kind::Property) {
        let Some(name) = property.child(Kind::Identifier) else {
            continue;
        };
        let text = name.text();
        if is_keyword(text) {
            continue;
        }
        if has_modifier(property, "const") {
            if text != SERIAL_VERSION && !constant.matches_whole(text) {
                report.report_at(
                    name.start(),
                    format!("Property name should use the {style} notation when the value can not be changed"),
                );
            }
            continue;
        }
        let is_allowed =
            is_free_value(property) || text.starts_with('_') || camel.matches_whole(text);
        if !is_allowed {
            report.report_at(
                name.start(),
                "Property name should start with a lowercase letter and use camel case",
            );
        }
    }
}

/// Whether the property may be a constant in all but name: a `val` of a file or an object, or one with a getter.
fn is_free_value(property: Psi<'_>) -> bool {
    let has_getter = property
        .child(Kind::PropertyAccessor)
        .is_some_and(|accessor| accessor.children().any(|part| part.text() == "get"));
    let is_value = property.child(Kind::ValKeyword).is_some();
    let is_of_object = property
        .parent()
        .is_some_and(|body| body.kind() == Kind::ClassBody && body.is_in(Kind::ObjectDeclaration));
    let is_free_member = is_of_object && !has_modifier(property, "override");
    has_getter || (is_value && (property.is_in(Kind::File) || is_free_member))
}
