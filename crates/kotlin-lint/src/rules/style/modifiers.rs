//! Rules about modifiers and what a class says it is: `ModifierOrder`,
//! `ProtectedMemberInFinalClass`, `OptionalAbstractKeyword` and `UnnecessaryInheritance`.

use tree_sitter::Node;

use super::shared::{
    child_of_kind, code_children, declaration_start, each_node, has_modifier, modifier_words,
    name_node,
};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The order Kotlin's coding conventions give modifiers; one may not come before another that is
/// earlier in this list.
const MODIFIER_ORDER: [&str; 28] = [
    "public",
    "protected",
    "private",
    "internal",
    "expect",
    "actual",
    "final",
    "open",
    "abstract",
    "sealed",
    "const",
    "external",
    "override",
    "lateinit",
    "tailrec",
    "vararg",
    "suspend",
    "inner",
    "enum",
    "annotation",
    "fun",
    "companion",
    "inline",
    "value",
    "infix",
    "operator",
    "data",
    "reified",
];

fn rank(word: &str) -> Option<usize> {
    MODIFIER_ORDER.iter().position(|listed| *listed == word)
}

struct ModifierOrder;

impl Rule for ModifierOrder {
    fn id(&self) -> &'static str {
        "ModifierOrder"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let Some(modifiers) = child_of_kind(node, "modifiers") else {
                return;
            };
            let ranks: Vec<usize> = modifier_words(file, node)
                .into_iter()
                .filter_map(rank)
                .collect();
            if !ranks.is_sorted() {
                report.report_at(
                    modifiers.start_byte(),
                    "Modifier order should be: visibility, expect/actual, final/open/abstract/sealed/const, external, override, lateinit, tailrec, vararg, suspend, inner, enum/annotation/fun, companion, inline/value, infix, operator, data.",
                );
            }
        });
    }
}

/// Whether the declaration is a plain class (not an interface, enum or annotation).
fn is_final_class(file: &SourceFile, class: Node<'_>) -> bool {
    let is_class = class.kind() == "class_declaration" && child_of_kind(class, "class").is_some();
    let words = modifier_words(file, class);
    let is_open = words.iter().any(|word| {
        matches!(
            *word,
            "open" | "abstract" | "sealed" | "enum" | "annotation"
        )
    });
    is_class && !is_open
}

struct ProtectedMemberInFinalClass;

impl Rule for ProtectedMemberInFinalClass {
    fn id(&self) -> &'static str {
        "ProtectedMemberInFinalClass"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            if !is_final_class(file, node) {
                return;
            }
            let Some(body) = child_of_kind(node, "class_body") else {
                return;
            };
            for member in code_children(body) {
                let is_member = matches!(
                    member.kind(),
                    "function_declaration" | "property_declaration"
                );
                let is_protected = has_modifier(file, member, "protected")
                    && !has_modifier(file, member, "override");
                if is_member && is_protected {
                    report.report_at(
                        declaration_start(file, member),
                        "Member with protected visibility in final class is private. Consider using private or internal as modifier.",
                    );
                }
            }
        });
    }
}

struct OptionalAbstractKeyword;

impl Rule for OptionalAbstractKeyword {
    fn id(&self) -> &'static str {
        "OptionalAbstractKeyword"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let is_interface =
                node.kind() == "class_declaration" && child_of_kind(node, "interface").is_some();
            if !is_interface {
                return;
            }
            let mut candidates = vec![node];
            if let Some(body) = child_of_kind(node, "class_body") {
                candidates.extend(code_children(body).into_iter().filter(|member| {
                    matches!(
                        member.kind(),
                        "function_declaration" | "property_declaration"
                    )
                }));
            }
            for candidate in candidates {
                let Some(modifiers) = child_of_kind(candidate, "modifiers") else {
                    continue;
                };
                let mut cursor = modifiers.walk();
                let abstract_modifier = modifiers
                    .children(&mut cursor)
                    .find(|child| file.text_of(*child).trim() == "abstract");
                if let Some(modifier) = abstract_modifier {
                    report.report_at(
                        modifier.start_byte(),
                        "The abstract keyword on this declaration is unnecessary.",
                    );
                }
            }
        });
    }
}

struct UnnecessaryInheritance;

impl Rule for UnnecessaryInheritance {
    fn id(&self) -> &'static str {
        "UnnecessaryInheritance"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let is_type = matches!(node.kind(), "class_declaration" | "object_declaration");
            let Some(specifiers) = child_of_kind(node, "delegation_specifiers").filter(|_| is_type)
            else {
                return;
            };
            let is_any = code_children(specifiers)
                .iter()
                .any(|specifier| matches!(file.text_of(*specifier).trim(), "Any()" | "Object()"));
            if let (true, Some(name)) = (is_any, name_node(node)) {
                report.report_at(
                    name.start_byte(),
                    "The super class Any is unnecessary and can be removed.",
                );
            }
        });
    }
}

/// The rules of this module.
pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ModifierOrder),
        Box::new(ProtectedMemberInFinalClass),
        Box::new(OptionalAbstractKeyword),
        Box::new(UnnecessaryInheritance),
    ]
}
