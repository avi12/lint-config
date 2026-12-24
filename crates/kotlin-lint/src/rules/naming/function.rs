//! detekt's rules for function names, their length and the names of parameters.

use tree_sitter::Node;

use super::declaration::{Declaration, Kind};
use super::walk::declarations;
use super::{Named, Options, Report, Rule, SourceFile};

const NOTHING_PATTERN: &str = "$^";

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Named::detekt_skipping("FunctionNaming", super::TEST_FOLDERS, function_naming),
        Named::detekt("FunctionMinLength", false, function_min_length),
        Named::detekt("FunctionMaxLength", false, function_max_length),
        Named::detekt("FunctionParameterNaming", true, function_parameter_naming),
        Named::detekt(
            "ConstructorParameterNaming",
            true,
            constructor_parameter_naming,
        ),
    ]
}

/// The simple name of the declared return type: `Foo` for `Foo`, `a.Foo` and `Foo<T>`, nothing for `Foo?`.
pub(super) fn return_type_name<'f>(file: &'f SourceFile, function: Node<'_>) -> Option<&'f str> {
    let mut cursor = function.walk();
    let mut is_after_parameters = false;
    let mut is_after_colon = false;
    for child in function.children(&mut cursor) {
        match child.kind() {
            "function_value_parameters" => is_after_parameters = true,
            ":" if is_after_parameters => is_after_colon = true,
            "user_type" if is_after_colon => return last_identifier(file, child),
            _ if is_after_colon => return None,
            _ => {}
        }
    }
    None
}

fn last_identifier<'f>(file: &'f SourceFile, node: Node<'_>) -> Option<&'f str> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .filter(|child| child.kind() == "identifier")
        .last()
        .map(|identifier| file.text_of(identifier))
}

/// Whether the class around `declaration` is one the rule's `excludeClassPattern` leaves out.
pub(super) fn is_excluded(options: &Options<'_>, declaration: &Declaration<'_>) -> bool {
    let pattern = options.pattern("excludeClassPattern", NOTHING_PATTERN);
    declaration
        .class_name
        .is_some_and(|name| pattern.is_match(name))
}

fn function_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let pattern = options.pattern("functionPattern", "[a-z][a-zA-Z0-9]*");
    for declaration in declarations(file) {
        if declaration.kind != Kind::Function || declaration.is_override() {
            continue;
        }
        let name = declaration.text(file);
        let is_factory = return_type_name(file, declaration.node) == Some(name);
        if pattern.is_match(name) || is_factory || is_excluded(options, &declaration) {
            continue;
        }
        report.report_at(
            declaration.name.start_byte(),
            format!(
                "Function names should match the pattern: {}",
                pattern.source
            ),
        );
    }
}

fn function_min_length(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let minimum = options.number("minimumFunctionNameLength", 3);
    for declaration in declarations(file) {
        let is_short = declaration.text(file).chars().count() < minimum;
        if declaration.kind == Kind::Function && !declaration.is_override() && is_short {
            report.report_at(
                declaration.name.start_byte(),
                format!("Function names should be at least {minimum} characters long."),
            );
        }
    }
}

fn function_max_length(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let maximum = options.number("maximumFunctionNameLength", 30);
    for declaration in declarations(file) {
        let is_long = declaration.text(file).chars().count() > maximum;
        if declaration.kind == Kind::Function && !declaration.is_override() && is_long {
            report.report_at(
                declaration.name.start_byte(),
                format!("Function names should be at most {maximum} characters long."),
            );
        }
    }
}

fn function_parameter_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let pattern = options.pattern("parameterPattern", "[a-z][A-Za-z0-9]*");
    for declaration in declarations(file) {
        let is_skipped = declaration.kind != Kind::FunctionParameter
            || declaration.is_in_override()
            || is_excluded(options, &declaration);
        if is_skipped || pattern.is_match(declaration.text(file)) {
            continue;
        }
        report.report_at(
            declaration.node.start_byte(),
            format!(
                "Function parameter names should match the pattern: {}",
                pattern.source
            ),
        );
    }
}

fn constructor_parameter_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let public = options.pattern("parameterPattern", "[a-z][A-Za-z0-9]*");
    let private = options.pattern("privateParameterPattern", "[a-z][A-Za-z0-9]*");
    for declaration in declarations(file) {
        let is_parameter = matches!(
            declaration.kind,
            Kind::PrimaryParameter | Kind::SecondaryParameter
        );
        if !is_parameter || declaration.is_override() || is_excluded(options, &declaration) {
            continue;
        }
        let (pattern, label) = if declaration.is_private() {
            (&private, "Constructor private parameter")
        } else {
            (&public, "Constructor parameter")
        };
        if pattern.is_match(declaration.plain(file)) {
            continue;
        }
        report.report_at(
            declaration.node.start_byte(),
            format!("{label} names should match the pattern: {}", pattern.source),
        );
    }
}
