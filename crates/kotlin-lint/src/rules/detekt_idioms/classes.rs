//! `NestedClassesVisibility`, `UnnecessaryAbstractClass` and `UnusedPrivateClass`.

use tree_sitter::Node;

use super::syntax::{
    child_of_kind, declaration_start, each_sound_node, has_modifier, named_children,
};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules() -> [Box<dyn Rule>; 3] {
    [
        Box::new(NestedClassesVisibility),
        Box::new(UnnecessaryAbstractClass),
        Box::new(UnusedPrivateClass),
    ]
}

fn is_interface(node: Node<'_>) -> bool {
    child_of_kind(node, "interface").is_some()
}

struct NestedClassesVisibility;

impl Rule for NestedClassesVisibility {
    fn id(&self) -> &'static str {
        "NestedClassesVisibility"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let is_internal_top = node.kind() == "class_declaration"
                && node
                    .parent()
                    .is_some_and(|parent| parent.kind() == "source_file")
                && !is_interface(node)
                && has_modifier(file, node, "internal");
            if !is_internal_top {
                return;
            }
            let body = child_of_kind(node, "class_body")
                .or_else(|| child_of_kind(node, "enum_class_body"));
            for member in body.map_or_else(Vec::new, named_children) {
                let is_type = match member.kind() {
                    "class_declaration" => {
                        !has_modifier(file, member, "data") && !has_modifier(file, member, "enum")
                    }
                    "object_declaration" => true,
                    _ => false,
                };
                if is_type && has_modifier(file, member, "public") {
                    report.report_at(
                        declaration_start(file, member),
                        "The explicit public modifier still results in an internal nested class.",
                    );
                }
            }
        });
    }
}

/// What an abstract class is made of.
#[derive(Default)]
struct Shape {
    abstract_members: usize,
    concrete_members: usize,
    /// An abstract member an interface could not declare.
    has_hidden_abstract: bool,
    has_parameters: bool,
    has_secondary: bool,
}

impl Shape {
    fn measure(file: &SourceFile, class: Node<'_>) -> Self {
        let mut shape = Self::default();
        let parameters = child_of_kind(class, "primary_constructor")
            .and_then(|found| child_of_kind(found, "class_parameters"))
            .map_or_else(Vec::new, named_children);
        for parameter in parameters
            .iter()
            .filter(|found| found.kind() == "class_parameter")
        {
            shape.has_parameters = true;
            let is_property = child_of_kind(*parameter, "val")
                .or_else(|| child_of_kind(*parameter, "var"))
                .is_some();
            shape.concrete_members += usize::from(is_property);
        }
        let members = child_of_kind(class, "class_body").map_or_else(Vec::new, named_children);
        for member in members {
            shape.has_secondary |= member.kind() == "secondary_constructor";
            if !matches!(
                member.kind(),
                "function_declaration" | "property_declaration"
            ) {
                continue;
            }
            if has_modifier(file, member, "abstract") {
                shape.abstract_members += 1;
                shape.has_hidden_abstract |= has_modifier(file, member, "protected")
                    || has_modifier(file, member, "internal");
            } else {
                shape.concrete_members += 1;
            }
        }
        shape
    }

    fn advice(&self) -> Option<&'static str> {
        const INTERFACE: &str =
            "An abstract class without a concrete member can be refactored to an interface.";
        const CONCRETE: &str =
            "An abstract class without an abstract member can be refactored to a concrete class.";
        let has_concrete = self.concrete_members > 0 || self.has_parameters;
        if self.abstract_members == 0 {
            if has_concrete {
                return Some(CONCRETE);
            }
            return (!self.has_secondary).then_some(INTERFACE);
        }
        let is_interface_like = !has_concrete && !self.has_secondary && !self.has_hidden_abstract;
        is_interface_like.then_some(INTERFACE)
    }
}

struct UnnecessaryAbstractClass;

impl Rule for UnnecessaryAbstractClass {
    fn id(&self) -> &'static str {
        "UnnecessaryAbstractClass"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            // Inherited members are only known to the compiler
            let is_candidate = node.kind() == "class_declaration"
                && !is_interface(node)
                && has_modifier(file, node, "abstract")
                && child_of_kind(node, "delegation_specifiers")
                    .is_none_or(|list| file.text_of(list).trim() == "Any()");
            if !is_candidate {
                return;
            }
            if let (Some(name), Some(message)) = (
                child_of_kind(node, "identifier"),
                Shape::measure(file, node).advice(),
            ) {
                report.report_at(name.start_byte(), message);
            }
        });
    }
}

/// Whether `name` stands more than once outside comments: any second mention, even one in a
/// string, may be a use.
fn has_other_mention(file: &SourceFile, name: &str) -> bool {
    let is_part = |letter: char| letter.is_alphanumeric() || letter == '_';
    file.text
        .match_indices(name)
        .filter(|&(start, _)| {
            let (before, after) = file.text.split_at(start);
            !before.ends_with(is_part)
                && !after
                    .strip_prefix(name)
                    .is_some_and(|rest| rest.starts_with(is_part))
                && !file.is_in_comment(start)
        })
        .nth(1)
        .is_some()
}

struct UnusedPrivateClass;

impl Rule for UnusedPrivateClass {
    fn id(&self) -> &'static str {
        "UnusedPrivateClass"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let mut classes = Vec::new();
        each_sound_node(file, &mut |node| {
            if node.kind() == "class_declaration" && has_modifier(file, node, "private") {
                classes.extend(child_of_kind(node, "identifier").map(|name| (node, name)));
            }
        });
        if classes.is_empty() {
            return;
        }
        for (class, name) in classes {
            let text = file.text_of(name).trim_matches('`');
            if !has_other_mention(file, text) {
                report.report_at(
                    declaration_start(file, class),
                    format!("Private class {text} is unused."),
                );
            }
        }
    }
}
