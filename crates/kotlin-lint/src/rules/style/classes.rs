//! Class-shape rules: `UtilityClassWithPublicConstructor`, `SerialVersionUIDInSerializableClass`,
//! `EqualsWithHashCodeExist`, `WrongEqualsTypeParameter` and `EqualsAlwaysReturnsTrueOrFalse`.

use tree_sitter::Node;

use super::shared::{
    child_of_kind, code_children, declaration_start, each_node, has_modifier, modifier_words,
    name_node, parameter_type, parameters_of,
};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The members of a class body.
fn members(node: Node<'_>) -> Vec<Node<'_>> {
    child_of_kind(node, "class_body").map_or_else(Vec::new, |body| {
        code_children(body)
            .into_iter()
            .filter(Node::is_named)
            .collect()
    })
}

struct UtilityClassWithPublicConstructor;

/// Whether the class has nothing but a companion object and a public way to be built.
fn is_utility_class(file: &SourceFile, class: Node<'_>) -> bool {
    let is_plain = class.kind() == "class_declaration"
        && child_of_kind(class, "class").is_some()
        && !modifier_words(file, class).iter().any(|word| {
            matches!(
                *word,
                "abstract" | "sealed" | "data" | "enum" | "annotation" | "inner" | "value"
            )
        });
    if !is_plain || child_of_kind(class, "delegation_specifiers").is_some() {
        return false;
    }
    let primary = child_of_kind(class, "primary_constructor");
    let has_parameters = primary
        .and_then(|node| child_of_kind(node, "class_parameters"))
        .is_some_and(|list| {
            code_children(list)
                .iter()
                .any(|child| child.kind() == "class_parameter")
        });
    let is_primary_hidden = primary.is_some_and(|node| {
        modifier_words(file, node)
            .iter()
            .any(|word| matches!(*word, "private" | "protected" | "internal"))
    });
    let items = members(class);
    let is_hidden_secondary = items.iter().any(|item| {
        item.kind() == "secondary_constructor"
            && modifier_words(file, *item)
                .iter()
                .any(|word| matches!(*word, "private" | "protected" | "internal"))
    });
    let others = items
        .iter()
        .filter(|item| item.kind() != "secondary_constructor")
        .collect::<Vec<_>>();
    let has_companion = others.iter().any(|item| item.kind() == "companion_object");
    let is_only_companions = others.iter().all(|item| item.kind() == "companion_object");
    has_companion
        && is_only_companions
        && !has_parameters
        && !is_primary_hidden
        && !is_hidden_secondary
}

impl Rule for UtilityClassWithPublicConstructor {
    fn id(&self) -> &'static str {
        "UtilityClassWithPublicConstructor"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            if is_utility_class(file, node) {
                report.report_at(
                    declaration_start(file, node),
                    "The class only contains utility functions. Consider defining it as an object.",
                );
            }
        });
    }
}

struct SerialVersionUid;

/// The `serialVersionUID` property of the companion object, if there is one.
fn serial_version_property<'tree>(file: &SourceFile, class: Node<'tree>) -> Option<Node<'tree>> {
    let companion = members(class)
        .into_iter()
        .find(|item| item.kind() == "companion_object")?;
    members(companion).into_iter().find(|item| {
        item.kind() == "property_declaration"
            && child_of_kind(*item, "variable_declaration")
                .and_then(name_node)
                .is_some_and(|name| file.text_of(name) == "serialVersionUID")
    })
}

/// Whether the property is `private const val serialVersionUID[: Long]`.
fn is_valid_serial_version(file: &SourceFile, property: Node<'_>) -> bool {
    let type_text = child_of_kind(property, "variable_declaration").map(|declaration| {
        file.text_of(declaration)
            .split_once(':')
            .map_or("", |(_, found)| found.trim())
    });
    has_modifier(file, property, "private")
        && has_modifier(file, property, "const")
        && type_text.is_none_or(|text| text.is_empty() || text == "Long")
}

impl Rule for SerialVersionUid {
    fn id(&self) -> &'static str {
        "SerialVersionUIDInSerializableClass"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let is_type = matches!(node.kind(), "class_declaration" | "object_declaration")
                && child_of_kind(node, "interface").is_none();
            let is_serializable =
                child_of_kind(node, "delegation_specifiers").is_some_and(|list| {
                    code_children(list)
                        .iter()
                        .any(|specifier| file.text_of(*specifier).trim() == "Serializable")
                });
            // Without its whole body, whether the property is there cannot be told
            if !is_type || !is_serializable || file.root().has_error() {
                return;
            }
            let message = "The class implements the `Serializable` interface and should thus define a `serialVersionUID`.";
            match serial_version_property(file, node) {
                None => {
                    if let Some(name) = name_node(node) {
                        report.report_at(name.start_byte(), message);
                    }
                }
                Some(property) if !is_valid_serial_version(file, property) => {
                    let name = child_of_kind(property, "variable_declaration").and_then(name_node);
                    report.report_at(
                        name.map_or(property.start_byte(), |found| found.start_byte()),
                        message,
                    );
                }
                Some(_) => {}
            }
        });
    }
}

/// Whether `function` is `override fun equals(other: Any?)`.
fn is_override_equals(file: &SourceFile, function: Node<'_>) -> bool {
    let parameters = parameters_of(function);
    let is_equals = name_node(function).is_some_and(|name| file.text_of(name) == "equals");
    is_equals
        && has_modifier(file, function, "override")
        && parameters
            .first()
            .is_some_and(|parameter| parameter_type(file, *parameter) == "Any?")
}

fn is_override_hash_code(file: &SourceFile, function: Node<'_>) -> bool {
    let is_hash_code = name_node(function).is_some_and(|name| file.text_of(name) == "hashCode");
    is_hash_code && has_modifier(file, function, "override") && parameters_of(function).is_empty()
}

struct EqualsWithHashCodeExist;

impl Rule for EqualsWithHashCodeExist {
    fn id(&self) -> &'static str {
        "EqualsWithHashCodeExist"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let is_type = matches!(node.kind(), "class_declaration" | "object_declaration");
            // detekt goes past a data class with all it holds
            let is_in_data_class = std::iter::successors(Some(node), Node::parent)
                .any(|above| has_modifier(file, above, "data"));
            if !is_type || is_in_data_class {
                return;
            }
            let functions: Vec<_> = members(node)
                .into_iter()
                .filter(|item| item.kind() == "function_declaration")
                .collect();
            let has_equals = functions
                .iter()
                .any(|function| is_override_equals(file, *function));
            let has_hash_code = functions
                .iter()
                .any(|function| is_override_hash_code(file, *function));
            if has_equals != has_hash_code
                && let Some(name) = name_node(node)
            {
                report.report_at(
                    name.start_byte(),
                    "A class should always override hashCode when overriding equals and the other way around.",
                );
            }
        });
    }
}

struct WrongEqualsTypeParameter;

impl Rule for WrongEqualsTypeParameter {
    fn id(&self) -> &'static str {
        "WrongEqualsTypeParameter"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let Some(name) = name_node(node).filter(|_| node.kind() == "function_declaration")
            else {
                return;
            };
            let parameters = parameters_of(node);
            let [only] = parameters.as_slice() else {
                return;
            };
            let is_wrong = file.text_of(name) == "equals"
                && !has_modifier(file, node, "override")
                && parameter_type(file, *only) != "Any?";
            if is_wrong {
                report.report_at(
                    name.start_byte(),
                    "equals() methods should only take one parameter of type Any?.",
                );
            }
        });
    }
}

struct EqualsAlwaysReturnsTrueOrFalse;

/// The boolean literals an `equals` body gives back, if it gives back nothing else.
fn returned_booleans<'file>(file: &'file SourceFile, function: Node<'_>) -> Vec<&'file str> {
    let Some(body) = child_of_kind(function, "function_body") else {
        return Vec::new();
    };
    let is_boolean = |node: Node<'_>| matches!(file.text_of(node), "true" | "false");
    if let Some(value) = code_children(body)
        .into_iter()
        .find(|child| child.kind() == "identifier")
    {
        return if is_boolean(value) {
            vec![file.text_of(value)]
        } else {
            Vec::new()
        };
    }
    let Some(block) = child_of_kind(body, "block") else {
        return Vec::new();
    };
    let mut values = Vec::new();
    let mut has_other = false;
    for statement in code_children(block).into_iter().filter(Node::is_named) {
        let value = code_children(statement)
            .into_iter()
            .find(Node::is_named)
            .filter(|found| statement.kind() == "return_expression" && is_boolean(*found));
        match value {
            Some(found) => values.push(file.text_of(found)),
            None => has_other = true,
        }
    }
    if has_other { Vec::new() } else { values }
}

impl Rule for EqualsAlwaysReturnsTrueOrFalse {
    fn id(&self) -> &'static str {
        "EqualsAlwaysReturnsTrueOrFalse"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let Some(name) = name_node(node).filter(|_| node.kind() == "function_declaration")
            else {
                return;
            };
            if !is_override_equals(file, node) {
                return;
            }
            let values = returned_booleans(file, node);
            let is_constant = values
                .first()
                .is_some_and(|first| values.iter().all(|value| value == first));
            if is_constant {
                report.report_at(
                    name.start_byte(),
                    "This equals function always returns the same result regardless of the input parameters.",
                );
            }
        });
    }
}

/// The rules of this module.
pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(UtilityClassWithPublicConstructor),
        Box::new(SerialVersionUid),
        Box::new(EqualsWithHashCodeExist),
        Box::new(WrongEqualsTypeParameter),
        Box::new(EqualsAlwaysReturnsTrueOrFalse),
    ]
}
