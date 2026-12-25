//! `UndocumentedPublicClass` and `UndocumentedPublicFunction`, on the compiler-shaped tree.

use super::shared::is_test_path;
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::psi::{Kind, Psi, tree_of, unquoted};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// What detekt calls a companion object without a name.
const DEFAULT_COMPANION: &str = "Companion";

/// Whether the declaration and all the types around it can be seen from outside.
fn is_exposed(node: Psi<'_>, is_protected_seen: bool) -> bool {
    let is_seen = |declaration: Psi<'_>| match declaration.visibility() {
        None => true,
        Some(word) => is_protected_seen && word == "protected",
    };
    !node.is_local() && is_seen(node) && node.owners().all(is_seen)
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

    /// Whether the settings let this type be looked at.
    fn is_searched(&self, node: Psi<'_>) -> bool {
        if node.kind() == Kind::ObjectDeclaration {
            return self.is_searching(Search::InnerObject);
        }
        // detekt does not go into an object it does not look at
        let is_in_object = node
            .owners()
            .any(|owner| owner.kind() == Kind::ObjectDeclaration);
        if is_in_object && !self.is_searching(Search::InnerObject) {
            return false;
        }
        if node.owners().next().is_none() {
            return true;
        }
        if node.child(Kind::InterfaceKeyword).is_some() {
            return self.is_searching(Search::InnerInterface);
        }
        if node.has_modifier("inner") {
            return self.is_searching(Search::Inner);
        }
        self.is_searching(Search::Nested)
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
        let Some(tree) = tree_of(file) else {
            return;
        };
        let is_protected_seen = self.is_searching(Search::Protected);
        for node in tree.nodes() {
            let is_type = matches!(node.kind(), Kind::Class | Kind::ObjectDeclaration);
            if !is_type
                || node.has_doc()
                || !is_exposed(node, is_protected_seen)
                || !self.is_searched(node)
            {
                continue;
            }
            let (offset, name) = node
                .name()
                .map_or((node.start(), DEFAULT_COMPANION), |name| {
                    (name.start(), unquoted(name.text()))
                });
            report.report_at(offset, format!("{name} is missing required documentation."));
        }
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
        let Some(tree) = tree_of(file) else {
            return;
        };
        for function in tree.all(Kind::Fun) {
            let is_checked = !function.has_modifier("override")
                && !function.has_doc()
                && is_exposed(function, self.is_protected_searched);
            let Some(name) = function.name().filter(|_| is_checked) else {
                continue;
            };
            report.report_at(
                name.start(),
                format!(
                    "The function {} is missing documentation.",
                    unquoted(name.text())
                ),
            );
        }
    }
}
