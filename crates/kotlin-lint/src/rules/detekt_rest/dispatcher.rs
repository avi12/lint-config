//! `InjectDispatcher`: `Dispatchers.IO` and its like written where it could be a parameter.

use super::syntax::{self, Import};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::psi::{self, Kind, Psi, Tree};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const RULE: &str = "InjectDispatcher";
const DEFAULT_NAMES: [&str; 3] = ["IO", "Default", "Unconfined"];
const PACKAGE: &str = "kotlinx.coroutines";
const HOLDER: &str = "Dispatchers";
const QUALIFIED_HOLDER: &str = "kotlinx.coroutines.Dispatchers";

/// Flags a dispatcher named in code; detekt lets only a parameter's default value name one.
pub(super) struct InjectDispatcher {
    names: Vec<String>,
}

impl InjectDispatcher {
    /// The rule with the config's `dispatcherNames`.
    pub(super) fn new(config: &Config) -> Self {
        let configured = config
            .detekt
            .rule(RULE)
            .map(|rule| {
                rule.strings("dispatcherNames")
                    .into_iter()
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .filter(|names| !names.is_empty());
        Self {
            names: configured.unwrap_or_else(|| DEFAULT_NAMES.map(str::to_owned).to_vec()),
        }
    }
}

/// How the file can name the dispatchers.
struct Scope<'t> {
    has_holder: bool,
    imports: Vec<Import<'t>>,
    tree: &'t Tree,
}

impl<'t> Scope<'t> {
    fn new(tree: &'t Tree) -> Self {
        let imports: Vec<_> = syntax::imports(tree).collect();
        let is_imported = imports.iter().any(|import| {
            (import.path == QUALIFIED_HOLDER && import.name() == Some(HOLDER))
                || (import.is_wildcard && import.path == PACKAGE)
        });
        let is_taken = imports
            .iter()
            .any(|import| import.path != QUALIFIED_HOLDER && import.name() == Some(HOLDER))
            || syntax::is_declared(tree, HOLDER);
        Self {
            has_holder: is_imported && !is_taken,
            imports,
            tree,
        }
    }

    /// Whether the name read at `reference` is one of kotlinx.coroutines' dispatchers.
    fn is_dispatcher(&self, reference: Psi<'t>, name: &str) -> bool {
        if let Some(receiver) = syntax::receiver_of(reference) {
            let text = receiver.text();
            return text == QUALIFIED_HOLDER || (self.has_holder && text == HOLDER);
        }
        let is_member_import = self.imports.iter().any(|import| {
            import.name() == Some(name)
                && import
                    .path
                    .strip_prefix(QUALIFIED_HOLDER)
                    .and_then(|rest| rest.strip_prefix('.'))
                    == Some(name)
        });
        is_member_import && !syntax::is_declared(self.tree, name)
    }
}

impl Rule for InjectDispatcher {
    fn id(&self) -> &'static str {
        RULE
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if !self
            .names
            .iter()
            .any(|name| file.text.contains(name.as_str()))
        {
            return;
        }
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        let scope = Scope::new(&tree);
        for reference in tree.all(Kind::ReferenceExpression) {
            let name = reference.text();
            if !self.names.iter().any(|known| known == name) {
                continue;
            }
            let is_exempt = reference.ancestors().any(|above| {
                matches!(
                    above.kind(),
                    Kind::ValueParameter | Kind::ImportDirective | Kind::PackageDirective
                )
            });
            if !is_exempt && scope.is_dispatcher(reference, name) {
                report.report_at(
                    reference.start(),
                    format!("Dispatcher {name} is used without dependency injection."),
                );
            }
        }
    }
}
