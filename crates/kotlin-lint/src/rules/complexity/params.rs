//! `LongParameterList`: a function or constructor with too many parameters.

use tree_sitter::Node;

use super::util::{
    all_of_kind, child_of_kind, containing_class, has_modifier, is_comment, is_local, name_node,
    plain,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_FUNCTION_THRESHOLD: usize = 6;
const DEFAULT_CONSTRUCTOR_THRESHOLD: usize = 7;

/// Reports functions and constructors with at least the configured number of parameters.
pub(super) struct LongParameterList {
    function_threshold: usize,
    constructor_threshold: usize,
    is_ignoring_defaults: bool,
    is_ignoring_data_classes: bool,
    ignored_annotations: Vec<String>,
}

impl LongParameterList {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("LongParameterList");
        let number = |key, default| {
            rule.as_ref()
                .map_or(default, |rule| rule.usize(key, default))
        };
        let flag = |key, default| {
            rule.as_ref()
                .map_or(default, |rule| rule.bool(key, default))
        };
        Self {
            function_threshold: number("functionThreshold", DEFAULT_FUNCTION_THRESHOLD),
            constructor_threshold: number("constructorThreshold", DEFAULT_CONSTRUCTOR_THRESHOLD),
            is_ignoring_defaults: flag("ignoreDefaultParameters", false),
            is_ignoring_data_classes: flag("ignoreDataClasses", true),
            ignored_annotations: rule.map_or_else(Vec::new, |rule| {
                rule.strings("ignoreAnnotatedParameter")
                    .into_iter()
                    .map(|name| name.trim_start_matches('@').to_owned())
                    .collect()
            }),
        }
    }

    fn constructor_signature<'t>(&self, list: Node<'t>) -> Signature<'t> {
        Signature {
            list,
            label: "constructor".to_owned(),
            threshold: self.constructor_threshold,
        }
    }

    fn is_ignored(&self, file: &SourceFile, parameter: Node<'_>) -> bool {
        if self.is_ignoring_defaults && parameter_has_default(parameter) {
            return true;
        }
        let mut found = Vec::new();
        for kind in ["modifiers", "parameter_modifiers"] {
            if let Some(modifiers) = child_of_kind(parameter, kind) {
                found.extend(all_of_kind(modifiers, "annotation"));
            }
        }
        found.into_iter().any(|annotation| {
            let text = file.text_of(annotation).trim_start_matches('@');
            let name = text.split(['(', ' ', '\n']).next().unwrap_or_default();
            let short = name.rsplit('.').next().unwrap_or(name);
            self.ignored_annotations
                .iter()
                .any(|ignored| ignored == name || ignored == short)
        })
    }

    fn check_list(&self, file: &SourceFile, report: &mut Report<'_>, signature: &Signature<'_>) {
        let Signature {
            list,
            label,
            threshold,
        } = signature;
        let (list, threshold) = (*list, *threshold);
        let parameters: Vec<Node<'_>> = {
            let mut cursor = list.walk();
            list.named_children(&mut cursor)
                .filter(|child| child.kind() == "parameter" || child.kind() == "class_parameter")
                .collect()
        };
        let count = parameters
            .iter()
            .filter(|parameter| !self.is_ignored(file, **parameter))
            .count();
        if count < threshold {
            return;
        }
        let printed: Vec<String> = parameters
            .iter()
            .map(|parameter| print_parameter(file, *parameter))
            .collect();
        report.report_at(
            list.start_byte(),
            format!(
                "The {label}({}) has too many parameters. The current threshold is set to \
                 {threshold}.",
                printed.join(", ")
            ),
        );
    }
}

/// A function parameter's `= value` sits after it in the list; a class parameter holds its own.
/// A parameter list to check, with how it is named in the message and its threshold.
struct Signature<'t> {
    list: Node<'t>,
    label: String,
    threshold: usize,
}

fn parameter_has_default(parameter: Node<'_>) -> bool {
    let mut cursor = parameter.walk();
    let is_inside = parameter
        .children(&mut cursor)
        .any(|child| child.kind() == "=");
    let mut next = parameter.next_sibling();
    while next.is_some_and(is_comment) {
        next = next.and_then(|node| node.next_sibling());
    }
    is_inside || next.is_some_and(|node| node.kind() == "=")
}

/// `name: Type` as detekt prints it: the type as written, without a default value.
fn print_parameter(file: &SourceFile, parameter: Node<'_>) -> String {
    let Some(name) = name_node_of_parameter(parameter) else {
        return String::new();
    };
    let mut cursor = parameter.walk();
    let children: Vec<Node<'_>> = parameter.children(&mut cursor).collect();
    let after_colon = children
        .iter()
        .skip_while(|child| child.kind() != ":")
        .skip(1);
    let type_nodes: Vec<&Node<'_>> = after_colon
        .take_while(|child| child.kind() != "=")
        .filter(|child| !is_comment(**child))
        .collect();
    let type_text = match (type_nodes.first(), type_nodes.last()) {
        (Some(first), Some(last)) => file
            .text
            .get(first.start_byte()..last.end_byte())
            .unwrap_or_default(),
        _ => "null",
    };
    format!("{}: {type_text}", plain(file.text_of(name)))
}

fn name_node_of_parameter(parameter: Node<'_>) -> Option<Node<'_>> {
    child_of_kind(parameter, "identifier")
}

impl Rule for LongParameterList {
    fn id(&self) -> &'static str {
        "LongParameterList"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        for function in all_of_kind(file.root(), "function_declaration") {
            let is_override = has_modifier(function, "override");
            let Some(list) = child_of_kind(function, "function_value_parameters") else {
                continue;
            };
            if is_override || is_local(function) || name_node(function).is_none() {
                continue;
            }
            let label = format!(
                "function {}",
                file.text_of(name_node(function).unwrap_or(function))
            );
            let signature = Signature {
                list,
                label,
                threshold: self.function_threshold,
            };
            self.check_list(file, report, &signature);
        }
        for class in all_of_kind(file.root(), "class_declaration") {
            let is_ignored = self.is_ignoring_data_classes && has_modifier(class, "data");
            if is_ignored {
                continue;
            }
            let Some(constructor) = child_of_kind(class, "primary_constructor") else {
                continue;
            };
            if let Some(list) = child_of_kind(constructor, "class_parameters") {
                self.check_list(file, report, &self.constructor_signature(list));
            }
        }
        for constructor in all_of_kind(file.root(), "secondary_constructor") {
            let is_in_data_class = self.is_ignoring_data_classes
                && containing_class(constructor).is_some_and(|class| has_modifier(class, "data"));
            let Some(list) = child_of_kind(constructor, "function_value_parameters") else {
                continue;
            };
            if !is_in_data_class {
                self.check_list(file, report, &self.constructor_signature(list));
            }
        }
    }
}
