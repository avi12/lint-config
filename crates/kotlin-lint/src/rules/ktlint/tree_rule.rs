//! A rule that reads Kotlin's own tree of a file and nothing else.

use crate::finding::Tool;
use crate::rules::psi::{Tree, tree_of};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// What a rule does with the tree of a file.
pub(super) type Check = fn(&Tree, &mut Report<'_>);

/// ktlint's name for a rule and what reads the tree. A file that is not valid Kotlin has no tree, so no findings.
struct TreeRule {
    id: &'static str,
    check: Check,
}

impl Rule for TreeRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if let Some(tree) = tree_of(file) {
            (self.check)(&tree, report);
        }
    }
}

/// The rules of `table`, each a name and its check.
pub(super) fn boxed(table: &[(&'static str, Check)]) -> Vec<Box<dyn Rule>> {
    table
        .iter()
        .map(|&(id, check)| -> Box<dyn Rule> { Box::new(TreeRule { id, check }) })
        .collect()
}
