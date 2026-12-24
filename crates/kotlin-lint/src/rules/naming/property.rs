//! detekt's rules for property and variable names and their length.

use super::declaration::{Kind, Owner};
use super::function::is_excluded;
use super::walk::declarations;
use super::{Named, Options, Report, Rule, SourceFile, is_nested_in};

const NAMES: &str = "[A-Za-z][_A-Za-z0-9]*";
const PRIVATE_NAMES: &str = "(_)?[A-Za-z][_A-Za-z0-9]*";
const UNDERSCORE: &str = "_";
const PROPERTY: &[&str] = &["property_declaration"];
/// Where `VariableNaming` leaves the names to the object's own rule.
const OUTSIDE_VARIABLES: &[&str] = &[
    "property_declaration",
    "object_declaration",
    "companion_object",
    "object_literal",
];

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Named::detekt("VariableNaming", true, variable_naming),
        Named::detekt("TopLevelPropertyNaming", true, top_level_property_naming),
        Named::detekt("ObjectPropertyNaming", true, object_property_naming),
        Named::detekt("VariableMinLength", false, variable_min_length),
        Named::detekt("VariableMaxLength", false, variable_max_length),
    ]
}

fn variable_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let public = options.pattern("variablePattern", "[a-z][A-Za-z0-9]*");
    let private = options.pattern("privateVariablePattern", "(_)?[a-z][A-Za-z0-9]*");
    for declaration in declarations(file) {
        let is_variable = declaration.kind == Kind::Property
            && matches!(declaration.owner, Owner::Class | Owner::Local)
            && !declaration.is_override()
            && !is_nested_in(declaration.node, OUTSIDE_VARIABLES);
        let name = declaration.text(file);
        if !is_variable || name == UNDERSCORE || is_excluded(options, &declaration) {
            continue;
        }
        let is_private_member = declaration.is_private() && declaration.owner == Owner::Class;
        let (pattern, label) = if is_private_member {
            (&private, "Private variable")
        } else {
            (&public, "Variable")
        };
        if !pattern.is_match(name) {
            report.report_at(
                declaration.name.start_byte(),
                format!("{label} names should match the pattern: {}", pattern.source),
            );
        }
    }
}

fn top_level_property_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let constant = options.pattern("constantPattern", "[A-Z][_A-Z0-9]*");
    let property = options.pattern("propertyPattern", NAMES);
    let private = options.pattern("privatePropertyPattern", "_?[A-Za-z][_A-Za-z0-9]*");
    for declaration in declarations(file) {
        if declaration.kind != Kind::Property || declaration.owner != Owner::File {
            continue;
        }
        let (pattern, label) = if declaration.is_const() {
            (&constant, "Top level constant")
        } else if declaration.is_private() {
            (&private, "Private top level property")
        } else {
            (&property, "Top level property")
        };
        if !pattern.is_match(declaration.text(file)) {
            report.report_at(
                declaration.name.start_byte(),
                format!("{label} names should match the pattern: {}", pattern.source),
            );
        }
    }
}

fn object_property_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let constant = options.pattern("constantPattern", NAMES);
    let property = options.pattern("propertyPattern", NAMES);
    let private = options.pattern("privatePropertyPattern", PRIVATE_NAMES);
    for declaration in declarations(file) {
        if declaration.kind != Kind::Property || declaration.owner != Owner::Object {
            continue;
        }
        let (pattern, label) = if declaration.is_const() {
            (&constant, "Object constant")
        } else if declaration.is_private() {
            (&private, "Private object property")
        } else {
            (&property, "Object property")
        };
        if !pattern.is_match(declaration.text(file)) {
            report.report_at(
                declaration.name.start_byte(),
                format!("{label} names should match the pattern: {}", pattern.source),
            );
        }
    }
}

fn variable_min_length(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let minimum = options.number("minimumVariableNameLength", 1);
    for declaration in declarations(file) {
        let name = declaration.text(file);
        let is_short = name.chars().count() < minimum;
        if is_variable_length_checked(&declaration, name) && is_short {
            report.report_at(
                declaration.name.start_byte(),
                format!("Variable names should be at least {minimum} characters long."),
            );
        }
    }
}

fn variable_max_length(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let maximum = options.number("maximumVariableNameLength", 64);
    for declaration in declarations(file) {
        let name = declaration.text(file);
        let is_long = name.chars().count() > maximum;
        if is_variable_length_checked(&declaration, name) && is_long {
            report.report_at(
                declaration.name.start_byte(),
                format!("Variable names should be at most {maximum} characters long."),
            );
        }
    }
}

fn is_variable_length_checked(
    declaration: &super::declaration::Declaration<'_>,
    name: &str,
) -> bool {
    declaration.kind == Kind::Property
        && !declaration.is_override()
        && name != UNDERSCORE
        && !is_nested_in(declaration.node, PROPERTY)
}
