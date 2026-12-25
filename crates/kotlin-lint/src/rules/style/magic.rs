//! `MagicNumber`: a number literal that is not named by a constant.

use tree_sitter::Node;

use super::shared::{ancestor_of_kind, code_children, each_node, is_test_path};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// One context in which detekt lets a number stand, each switched by a setting of the rule.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ignore {
    HashCode,
    Property,
    LocalVariable,
    Constant,
    CompanionProperty,
    Annotation,
    NamedArgument,
    Enum,
    Range,
    Extension,
}

const HEX_RADIX: u32 = 16;
const BINARY_RADIX: u32 = 2;

/// The setting that switches each context, with detekt's default.
const IGNORE_SETTINGS: [(Ignore, &str, bool); 10] = [
    (Ignore::HashCode, "ignoreHashCodeFunction", true),
    (Ignore::Property, "ignorePropertyDeclaration", false),
    (
        Ignore::LocalVariable,
        "ignoreLocalVariableDeclaration",
        false,
    ),
    (Ignore::Constant, "ignoreConstantDeclaration", true),
    (
        Ignore::CompanionProperty,
        "ignoreCompanionObjectPropertyDeclaration",
        true,
    ),
    (Ignore::Annotation, "ignoreAnnotation", false),
    (Ignore::NamedArgument, "ignoreNamedArgument", true),
    (Ignore::Enum, "ignoreEnums", false),
    (Ignore::Range, "ignoreRanges", false),
    (Ignore::Extension, "ignoreExtensionFunctions", true),
];

/// What the rule ignores; detekt's defaults where the config is silent.
pub(super) struct MagicNumber {
    numbers: Vec<f64>,
    contexts: Vec<Ignore>,
}

impl MagicNumber {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("MagicNumber");
        let contexts = IGNORE_SETTINGS
            .iter()
            .filter(|(_, key, default)| {
                rule.as_ref()
                    .map_or(*default, |found| found.bool(key, *default))
            })
            .map(|(context, _, _)| *context)
            .collect();
        let listed = rule
            .as_ref()
            .map_or_else(Vec::new, |found| found.strings("ignoreNumbers"));
        let numbers = if listed.is_empty() {
            vec![-1.0, 0.0, 1.0, 2.0]
        } else {
            listed.iter().filter_map(|text| text.parse().ok()).collect()
        };
        Self { numbers, contexts }
    }

    fn is_ignoring(&self, context: Ignore) -> bool {
        self.contexts.contains(&context)
    }
}

/// The value of a number literal's text, as detekt reads it: one `L`, `d` and `f` dropped in turn, and nothing for what
/// Java cannot read then (an unsigned number, a hexadecimal one after a minus or past 64 bits).
fn literal_value(text: &str, is_negated: bool) -> Option<f64> {
    let lower = text.replace('_', "").to_ascii_lowercase();
    let digits = ['l', 'd', 'f'].iter().fold(lower.as_str(), |rest, suffix| {
        rest.strip_suffix(*suffix).unwrap_or(rest)
    });
    let radix = match digits.get(..2) {
        Some("0x") => HEX_RADIX,
        Some("0b") => BINARY_RADIX,
        _ => {
            return digits
                .parse()
                .ok()
                .map(|value: f64| if is_negated { -value } else { value });
        }
    };
    if is_negated {
        return None;
    }
    let whole = i64::from_str_radix(digits.get(2..)?, radix).ok()?;
    // Through text, for want of a lossless conversion
    whole.to_string().parse().ok()
}

/// Whether the literal is the whole body of a function, or a `return` that is alone in its block.
fn is_function_result(literal: Node<'_>) -> bool {
    let Some(parent) = literal.parent() else {
        return false;
    };
    if parent.kind() == "function_body" {
        return true;
    }
    if parent.kind() != "return_expression" {
        return false;
    }
    let Some(container) = parent.parent() else {
        return false;
    };
    match container.kind() {
        "if_expression" => true,
        "when_entry" => container
            .child(0)
            .is_some_and(|first| first.kind() == "else"),
        "block" | "lambda_literal" | "statements" => {
            code_children(container)
                .iter()
                .filter(|child| child.is_named() && child.kind() != "lambda_parameters")
                .count()
                == 1
        }
        _ => false,
    }
}

impl MagicNumber {
    fn is_ignored_by_context(&self, file: &SourceFile, literal: Node<'_>) -> bool {
        let property = ancestor_of_kind(literal, &["property_declaration"]);
        let is_member_property = property.is_some_and(|node| {
            node.parent().is_some_and(|above| {
                matches!(
                    above.kind(),
                    "source_file" | "class_body" | "enum_class_body"
                )
            })
        });
        let is_in_property = property.is_some() && is_member_property;
        let is_const = property.is_some_and(|node| {
            file.text_of(node).trim_start().starts_with("const")
                || file.text_of(node).contains("const val")
        });
        let is_companion = is_in_property
            && property
                .and_then(|node| node.parent())
                .and_then(|body| body.parent())
                .is_some_and(|owner| owner.kind() == "companion_object");
        let is_local = property.is_some() && !is_member_property;
        if (self.is_ignoring(Ignore::Property) && is_in_property)
            || (self.is_ignoring(Ignore::Constant) && is_in_property && is_const)
            || (self.is_ignoring(Ignore::CompanionProperty) && is_companion)
            || (self.is_ignoring(Ignore::LocalVariable) && is_local)
        {
            return true;
        }
        if self.is_ignoring(Ignore::Annotation)
            && ancestor_of_kind(literal, &["annotation"]).is_some()
        {
            return true;
        }
        if self.is_ignoring(Ignore::Enum) && ancestor_of_kind(literal, &["enum_entry"]).is_some() {
            return true;
        }
        if self.is_ignoring(Ignore::Range) && is_range_end(literal) {
            return true;
        }
        let function = ancestor_of_kind(literal, &["function_declaration"]);
        let function_name = function.and_then(|node| name_of(file, node));
        if self.is_ignoring(Ignore::HashCode) && function_name == Some("hashCode") {
            return true;
        }
        if self.is_ignoring(Ignore::Extension)
            && function.is_some_and(|node| is_extension(file, node))
        {
            return true;
        }
        self.is_ignoring(Ignore::NamedArgument) && is_named_argument(literal)
    }
}

/// Whether the literal is in a constant at the top of the file that the grammar read as an assignment, as it does after
/// two annotations.
fn is_misread_constant(file: &SourceFile, literal: Node<'_>) -> bool {
    std::iter::successors(Some(literal), Node::parent)
        .filter(|node| node.kind() == "assignment")
        .filter(|node| {
            node.parent()
                .is_some_and(|above| above.kind() == "source_file")
        })
        .any(|node| file.text_of(node).contains("const val"))
}

fn name_of<'file>(file: &'file SourceFile, declaration: Node<'_>) -> Option<&'file str> {
    code_children(declaration)
        .iter()
        .find(|child| child.kind() == "identifier")
        .map(|child| file.text_of(*child))
}

/// Whether a function is declared on a receiver type (`fun Int.f()`).
fn is_extension(file: &SourceFile, function: Node<'_>) -> bool {
    let header = file
        .text
        .get(function.start_byte()..)
        .and_then(|rest| rest.split('(').next())
        .unwrap_or_default();
    header.contains('.')
}

/// Whether the literal is the default value of a parameter (the grammar puts it after the parameter).
fn is_default_value(literal: Node<'_>) -> bool {
    let is_after_equals = literal
        .prev_sibling()
        .is_some_and(|before| before.kind() == "=");
    let is_in_parameters = literal.parent().is_some_and(|parent| {
        matches!(
            parent.kind(),
            "parameter" | "class_parameter" | "function_value_parameters" | "class_parameters"
        )
    });
    is_after_equals && is_in_parameters
}

fn is_range_end(literal: Node<'_>) -> bool {
    literal
        .parent()
        .is_some_and(|parent| parent.kind() == "range_expression")
}

fn is_named_argument(literal: Node<'_>) -> bool {
    literal.parent().is_some_and(|parent| {
        parent.kind() == "value_argument"
            && code_children(parent)
                .iter()
                .any(|child| child.kind() == "=")
    })
}

fn is_script(path: &str) -> bool {
    std::path::Path::new(path)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("kts"))
}

impl Rule for MagicNumber {
    fn id(&self) -> &'static str {
        "MagicNumber"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if is_test_path(&file.path) || is_script(&file.path) {
            return;
        }
        each_node(file.root(), &mut |node| {
            if !matches!(node.kind(), "number_literal" | "float_literal") {
                return;
            }
            let parent = node.parent();
            if is_default_value(node) {
                return;
            }
            if is_function_result(node) {
                return;
            }
            let is_signed = parent.is_some_and(|above| {
                matches!(above.kind(), "unary_expression" | "prefix_expression")
            });
            let before = file.text.get(..node.start_byte()).unwrap_or_default();
            let is_negated = is_signed && before.ends_with('-');
            // `- 5` with a space is no number for Java
            let is_apart = is_signed && !is_negated && before.trim_end().ends_with('-');
            if is_apart || is_misread_constant(file, node) {
                return;
            }
            let Some(value) = literal_value(file.text_of(node), is_negated) else {
                return;
            };
            if self.numbers.contains(&value) || self.is_ignored_by_context(file, node) {
                return;
            }
            report.report_at(
                node.start_byte(),
                "This expression contains a magic number. Consider defining it to a well named constant.",
            );
        });
    }
}
