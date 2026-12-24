//! `UndocumentedPublicClass` and `UndocumentedPublicFunction`.

use tree_sitter::Node;

use super::shared::{
    child_of_kind, each_node, has_kdoc, has_modifier, is_test_path, modifier_words, name_node,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Kinds of node that are classes, objects and interfaces.
const TYPE_KINDS: [&str; 3] = [
    "class_declaration",
    "object_declaration",
    "companion_object",
];

/// Whether the declaration (and the types around it) can be seen from outside; `None` when it is
/// local to a function or an anonymous object, which the rules never look at.
fn is_exposed(file: &SourceFile, node: Node<'_>, is_protected_seen: bool) -> Option<bool> {
    let mut current = Some(node);
    while let Some(declaration) = current {
        let kind = declaration.kind();
        if matches!(
            kind,
            "function_declaration"
                | "object_literal"
                | "enum_entry"
                | "getter"
                | "setter"
                | "lambda_literal"
        ) && declaration.id() != node.id()
        {
            return None;
        }
        if TYPE_KINDS.contains(&kind) || declaration.id() == node.id() {
            let words = modifier_words(file, declaration);
            let is_hidden = words.iter().any(|word| match *word {
                "private" | "internal" => true,
                "protected" => !is_protected_seen,
                _ => false,
            });
            if is_hidden {
                return Some(false);
            }
        }
        current = declaration.parent();
    }
    Some(true)
}

/// A kind of nested type or visibility the class rule may be told to look at.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Search {
    Nested,
    Inner,
    InnerObject,
    InnerInterface,
    Protected,
}

/// The setting that switches each search, with detekt's default.
const SEARCH_SETTINGS: [(Search, &str, bool); 5] = [
    (Search::Nested, "searchInNestedClass", true),
    (Search::Inner, "searchInInnerClass", true),
    (Search::InnerObject, "searchInInnerObject", true),
    (Search::InnerInterface, "searchInInnerInterface", true),
    (Search::Protected, "searchInProtectedClass", false),
];

pub(super) struct UndocumentedPublicClass {
    searches: Vec<Search>,
}

impl UndocumentedPublicClass {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("UndocumentedPublicClass");
        let searches = SEARCH_SETTINGS
            .iter()
            .filter(|(_, key, default)| {
                rule.as_ref()
                    .map_or(*default, |found| found.bool(key, *default))
            })
            .map(|(search, _, _)| *search)
            .collect();
        Self { searches }
    }

    fn is_searching(&self, search: Search) -> bool {
        self.searches.contains(&search)
    }

    /// Whether the settings let this nested type be looked at.
    fn is_searched(&self, file: &SourceFile, node: Node<'_>) -> bool {
        let is_nested = node
            .parent()
            .and_then(|body| body.parent())
            .is_some_and(|owner| TYPE_KINDS.contains(&owner.kind()));
        if !is_nested {
            return true;
        }
        let is_interface = child_of_kind(node, "interface").is_some();
        let is_object = node.kind() != "class_declaration";
        self.is_searching(Search::Nested)
            && (!has_modifier(file, node, "inner") || self.is_searching(Search::Inner))
            && (!is_interface || self.is_searching(Search::InnerInterface))
            && (!is_object || self.is_searching(Search::InnerObject))
    }
}

impl Rule for UndocumentedPublicClass {
    fn id(&self) -> &'static str {
        "UndocumentedPublicClass"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if is_test_path(&file.path) {
            return;
        }
        each_node(file.root(), &mut |node| {
            if !TYPE_KINDS.contains(&node.kind()) {
                return;
            }
            let is_exposed =
                is_exposed(file, node, self.is_searching(Search::Protected)) == Some(true);
            if !is_exposed || has_kdoc(file, node) || !self.is_searched(file, node) {
                return;
            }
            let (offset, name) = name_node(node).map_or((node.start_byte(), ""), |identifier| {
                (identifier.start_byte(), file.text_of(identifier))
            });
            report.report_at(offset, format!("{name} is missing required documentation."));
        });
    }
}

pub(super) struct UndocumentedPublicFunction {
    is_protected_searched: bool,
}

impl UndocumentedPublicFunction {
    pub(super) fn new(config: &Config) -> Self {
        let is_protected_searched = config
            .detekt
            .rule("UndocumentedPublicFunction")
            .is_some_and(|found| found.bool("searchProtectedFunction", false));
        Self {
            is_protected_searched,
        }
    }
}

impl Rule for UndocumentedPublicFunction {
    fn id(&self) -> &'static str {
        "UndocumentedPublicFunction"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if is_test_path(&file.path) {
            return;
        }
        each_node(file.root(), &mut |node| {
            if node.kind() != "function_declaration" || has_modifier(file, node, "override") {
                return;
            }
            let is_exposed = is_exposed(file, node, self.is_protected_searched) == Some(true);
            if !is_exposed || has_kdoc(file, node) {
                return;
            }
            let Some(identifier) = name_node(node) else {
                return;
            };
            report.report_at(
                identifier.start_byte(),
                format!(
                    "The function {} is missing documentation.",
                    file.text_of(identifier)
                ),
            );
        });
    }
}
