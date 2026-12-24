//! `BooleanPropertyNaming`: a property that is visibly a Boolean and is not named like one.

use tree_sitter::Node;

use crate::config::Config;
use crate::finding::Tool;
use crate::pattern::Pattern;
use crate::rules::approx::scan::{child_of_kind, has_modifier, identifier_of, walk};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_PATTERN: &str = "^(is|has|are)";
const COMPARISONS: [&str; 10] = ["==", "!=", "===", "!==", "<", ">", "<=", ">=", "&&", "||"];

/// Reports a property whose written type or whose value's shape is Boolean; one whose type only a
/// call decides is missed.
pub(super) struct BooleanPropertyNaming {
    pattern: Pattern,
    source: String,
}

impl BooleanPropertyNaming {
    pub(super) fn new(config: &Config) -> Self {
        let source = config.detekt.rule("BooleanPropertyNaming").map_or_else(
            || DEFAULT_PATTERN.to_owned(),
            |found| found.string("allowedPattern", DEFAULT_PATTERN).to_owned(),
        );
        Self {
            pattern: Pattern::new(&source),
            source,
        }
    }
}

/// The `operator` written between the two sides of `node`.
fn operator_of<'file>(file: &'file SourceFile, node: Node<'_>) -> &'file str {
    node.child_by_field_name("operator")
        .map_or("", |operator| file.text_of(operator))
}

/// Whether the value can only be a Boolean, whatever the names in it are.
fn is_boolean_value(file: &SourceFile, value: Node<'_>) -> bool {
    match value.kind() {
        "parenthesized_expression" => value
            .named_child(0)
            .is_some_and(|inner| is_boolean_value(file, inner)),
        "in_expression" | "is_expression" => true,
        "unary_expression" => {
            let text = file.text_of(value);
            text.starts_with('!') && !text.ends_with("!!")
        }
        "binary_expression" => {
            let operator = operator_of(file, value);
            // `call<Type>(x)` reads as two comparisons in this grammar
            let is_type_argument = operator == ">"
                && value
                    .child_by_field_name("left")
                    .is_some_and(|left| operator_of(file, left) == "<");
            COMPARISONS.contains(&operator) && !is_type_argument
        }
        _ => matches!(file.text_of(value), "true" | "false"),
    }
}

fn is_boolean_type(file: &SourceFile, declaration: Node<'_>) -> Option<bool> {
    let (_, written) = file.text_of(declaration).split_once(':')?;
    let name = written.split('=').next().unwrap_or_default().trim();
    let plain = name.strip_suffix('?').unwrap_or(name);
    Some(matches!(plain, "Boolean" | "kotlin.Boolean"))
}

/// The name node of a declaration that is a Boolean property.
fn boolean_property<'tree>(file: &SourceFile, node: Node<'tree>) -> Option<Node<'tree>> {
    if has_modifier(file, node, "override") || has_modifier(file, node, "const") {
        return None;
    }
    if node.kind() == "class_parameter" {
        let mut cursor = node.walk();
        let is_property = node
            .children(&mut cursor)
            .any(|child| matches!(file.text_of(child), "val" | "var"));
        let is_boolean = is_property && is_boolean_type(file, node) == Some(true);
        return identifier_of(node).filter(|_| is_boolean);
    }
    let declaration = child_of_kind(node, "variable_declaration")?;
    let is_boolean = is_boolean_type(file, declaration).unwrap_or_else(|| {
        declaration
            .next_named_sibling()
            .is_some_and(|value| is_boolean_value(file, value))
    });
    identifier_of(declaration).filter(|_| is_boolean)
}

impl Rule for BooleanPropertyNaming {
    fn id(&self) -> &'static str {
        "BooleanPropertyNaming"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        walk(file.root(), &mut |node| {
            if !matches!(node.kind(), "property_declaration" | "class_parameter") {
                return;
            }
            let Some(name) = boolean_property(file, node) else {
                return;
            };
            let text = file.text_of(name);
            if !self.pattern.matches_in(text) {
                report.report_at(
                    name.start_byte(),
                    format!(
                        "Boolean property name should match a {} pattern. Actual name is {text}",
                        self.source
                    ),
                );
            }
        });
    }
}
