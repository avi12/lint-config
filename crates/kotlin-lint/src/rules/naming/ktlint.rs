//! ktlint's `class-naming`, `function-naming` and `property-naming`.

use super::function::return_type_name;
use super::pattern::Pattern;
use super::walk::{Declaration, Kind, Owner, declarations, strip_backticks};
use super::{Named, Options, Report, Rule, SourceFile};

const PASCAL: &str = "[A-Z][A-Za-z0-9]*";
const CAMEL: &str = "[a-z][A-Za-z0-9]*";
const SCREAMING: &str = "[A-Z][_A-Z0-9]*";
const TEST_LIBRARIES: [&str; 3] = ["kotlin.test", "org.junit", "org.testng"];

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Named::ktlint("class-naming", class_naming),
        Named::ktlint("function-naming", function_naming),
        Named::ktlint("property-naming", property_naming),
    ]
}

fn is_match(pattern: &str, name: &str) -> bool {
    Pattern::parse(pattern).is_none_or(|parsed| parsed.is_full_match(name))
}

fn class_naming(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    for declaration in declarations(file) {
        if declaration.kind.is_class_like() && !is_match(PASCAL, declaration.text(file)) {
            report.report_at(
                declaration.name.start_byte(),
                "Class or object name should start with an uppercase letter and use camel case",
            );
        }
    }
}

/// Whether the file imports a test library, whose functions may have backticked names.
fn imports_test_library(file: &SourceFile) -> bool {
    let root = file.root();
    let mut cursor = root.walk();
    root.children(&mut cursor)
        .filter(|child| child.kind() == "import")
        .any(|import| {
            let path = file.text_of(import).trim_start_matches("import").trim();
            TEST_LIBRARIES
                .iter()
                .any(|library| path.starts_with(library))
        })
}

/// Whether the function is named after what it returns (a factory function).
fn is_factory(file: &SourceFile, function: &Declaration<'_>) -> bool {
    let name = function.text(file);
    if let Some(returned) = return_type_name(file, function.node) {
        return returned == name;
    }
    let mut cursor = function.node.walk();
    let Some(body) = function
        .node
        .children(&mut cursor)
        .find(|child| child.kind() == "function_body")
    else {
        return false;
    };
    let mut inner = body.walk();
    let Some(call) = body
        .children(&mut inner)
        .find(|child| child.kind() == "call_expression")
    else {
        return false;
    };
    call.child(0)
        .is_some_and(|callee| file.text_of(callee) == name)
}

fn function_naming(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    let allows_backticks = imports_test_library(file);
    for declaration in declarations(file) {
        if declaration.kind != Kind::Function || declaration.is_override() {
            continue;
        }
        let raw = declaration.text(file);
        let is_backticked = raw != strip_backticks(raw);
        let is_allowed = (is_backticked && allows_backticks)
            || is_match(CAMEL, strip_backticks(raw))
            || is_factory(file, &declaration);
        if !is_allowed {
            report.report_at(
                declaration.name.start_byte(),
                "Function name should start with a lowercase letter (except factory methods) and use camel case",
            );
        }
    }
}

fn property_naming(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    for declaration in declarations(file) {
        let name = declaration.text(file);
        if declaration.kind != Kind::Property || declaration.has_getter() || name.starts_with('_') {
            continue;
        }
        if declaration.is_const() {
            if !is_match(SCREAMING, name) {
                report.report_at(
                    declaration.name.start_byte(),
                    "Property name should use the screaming snake case notation when the value can not be changed",
                );
            }
            continue;
        }
        let is_free_value = matches!(declaration.owner, Owner::File | Owner::Object)
            && declaration.is_val()
            && !declaration.is_override();
        if !is_free_value && !is_match(CAMEL, name) {
            report.report_at(
                declaration.name.start_byte(),
                "Property name should start with a lowercase letter and use camel case",
            );
        }
    }
}
