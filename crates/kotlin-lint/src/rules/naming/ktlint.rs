//! ktlint's `class-naming`, `function-naming` and `property-naming`.

use tree_sitter::Node;

use super::function::return_type_name;
use super::walk::{Declaration, Kind, Owner, declarations, strip_backticks};
use super::{Named, Options, Report, Rule, SourceFile};
use crate::pattern::Pattern;

const PASCAL: &str = "[A-Z][A-Za-z\\d]*";
const CAMEL: &str = "[a-z][A-Za-z0-9]*";
const TEST_NAME: &str = "(`.*`)|([a-z][A-Za-z\\d_]*)";
const SCREAMING: &str = "[A-Z][_A-Z0-9]*";
/// The constant Java's serialization looks for by this very name.
const SERIAL_VERSION: &str = "serialVersionUID";
/// The setting that names the annotations whose functions may have any name.
const IGNORED_ANNOTATIONS: &str = "ktlint_function_naming_ignore_when_annotated_with";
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

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Named::ktlint("class-naming", class_naming),
        Named::ktlint("function-naming", function_naming),
        Named::ktlint("property-naming", property_naming),
    ]
}

/// Whether `name` is a keyword, in backticks or not (an empty one is a name the parser made up).
fn is_keyword(name: &str) -> bool {
    let plain = strip_backticks(name);
    plain.is_empty() || KEYWORDS.contains(&plain)
}

/// Whether the file imports something whose path starts like one of `libraries`.
fn has_import_of(file: &SourceFile, libraries: &[&str]) -> bool {
    let root = file.root();
    let mut cursor = root.walk();
    root.children(&mut cursor)
        .filter(|child| child.kind() == "import")
        .any(|import| {
            let path = file.text_of(import).trim_start_matches("import").trim();
            libraries.iter().any(|library| path.starts_with(library))
        })
}

fn class_naming(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    let pascal = Pattern::of_any_alphabet(PASCAL);
    let allows_backticks = has_import_of(file, &[CLASS_TEST_LIBRARY]);
    for declaration in declarations(file) {
        let name = declaration.text(file);
        let is_allowed = pascal.matches_whole(name)
            || is_keyword(name)
            || (allows_backticks && name.starts_with('`'));
        if declaration.kind.is_class_like() && !is_allowed {
            report.report_at(
                declaration.name.start_byte(),
                "Class or object name should start with an uppercase letter and use camel case",
            );
        }
    }
}

/// Whether the function is named after what it returns (a factory function).
fn is_factory(file: &SourceFile, function: &Declaration<'_>) -> bool {
    let name = function.plain(file);
    let mut cursor = function.node.walk();
    let children: Vec<Node<'_>> = function.node.children(&mut cursor).collect();
    let has_return_type = children
        .iter()
        .skip_while(|child| child.kind() != "function_value_parameters")
        .any(|child| child.kind() == ":");
    if has_return_type {
        return return_type_name(file, function.node) == Some(name);
    }
    let Some(body) = children
        .iter()
        .find(|child| child.kind() == "function_body")
    else {
        return false;
    };
    let mut inner = body.walk();
    let Some(value) = body
        .children(&mut inner)
        .filter(|child| !child.kind().contains("comment"))
        .nth(1)
    else {
        return false;
    };
    // the grammar nests `Name(1) { }` in two calls and reads `Name<Type>(1)` as comparisons
    let mut callee = value;
    while let Some(first) = callee.child(0) {
        callee = first;
        if !matches!(callee.kind(), "call_expression" | "binary_expression") {
            break;
        }
    }
    let is_call = file.text_of(value).contains(['(', '{']) && value.child_count() > 0;
    is_call && callee.kind() == "identifier" && file.text_of(callee) == name
}

fn function_naming(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    let is_test = has_import_of(file, &TEST_LIBRARIES);
    let allowed = Pattern::of_any_alphabet(if is_test { TEST_NAME } else { CAMEL });
    let ignored = report.config().editorconfig.get(IGNORED_ANNOTATIONS);
    for declaration in declarations(file) {
        if declaration.kind != Kind::Function || declaration.is_override() {
            continue;
        }
        let name = declaration.text(file);
        let is_allowed = allowed.matches_whole(name)
            || is_keyword(name)
            || is_factory(file, &declaration)
            || ignored.is_some_and(|names| is_annotated(file, declaration.node, names));
        if !is_allowed {
            report.report_at(
                declaration.name.start_byte(),
                "Function name should start with a lowercase letter (except factory methods) and use camel case",
            );
        }
    }
}

/// Whether the function has an annotation of the comma-separated `names` (lowercase, as the config keeps them).
fn is_annotated(file: &SourceFile, function: Node<'_>, names: &str) -> bool {
    let mut cursor = function.walk();
    let Some(modifiers) = function
        .children(&mut cursor)
        .find(|child| child.kind() == "modifiers")
    else {
        return false;
    };
    let mut inner = modifiers.walk();
    modifiers
        .children(&mut inner)
        .filter(|child| child.kind() == "annotation")
        .any(|annotation| {
            let text = file.text_of(annotation).trim_start_matches('@');
            let path = text.split(['(', '<', ' ']).next().unwrap_or(text);
            let name = path.rsplit('.').next().unwrap_or(path).to_lowercase();
            names.split(',').any(|wanted| wanted.trim() == name)
        })
}

fn property_naming(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    let camel = Pattern::of_any_alphabet(CAMEL);
    let screaming = Pattern::of_any_alphabet(SCREAMING);
    for declaration in declarations(file) {
        let name = declaration.text(file);
        if declaration.kind != Kind::Property || is_keyword(name) {
            continue;
        }
        if declaration.is_const() {
            if name != SERIAL_VERSION && !screaming.matches_whole(name) {
                report.report_at(
                    declaration.name.start_byte(),
                    "Property name should use the screaming snake case notation when the value can not be changed",
                );
            }
            continue;
        }
        let is_free_value = match declaration.owner {
            Owner::File => declaration.is_val(),
            Owner::Object => declaration.is_val() && !declaration.is_override(),
            Owner::Class | Owner::Local => false,
        };
        let is_allowed = is_free_value
            || declaration.has_getter()
            || name.starts_with('_')
            || camel.matches_whole(name);
        if !is_allowed {
            report.report_at(
                declaration.name.start_byte(),
                "Property name should start with a lowercase letter and use camel case",
            );
        }
    }
}
