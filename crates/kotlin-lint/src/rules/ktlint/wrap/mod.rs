//! ktlint rules about line breaks inside expressions and lists.

mod blocks;
mod branches;
mod expressions;
mod lines;
mod marks;
mod psi;
mod walk;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

use psi::{Tree, tree_of};

/// What a rule does with the tree of a file.
type Check = fn(&Tree, &mut Report<'_>);

/// A rule of this family: ktlint's name for it and what reads the tree.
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

/// Every rule of this family. ktlint's `condition-wrapping` is not among them: in 1.8.0 it checks nothing.
const RULES: [(&str, Check); 21] = [
    ("annotation", marks::check_annotations),
    ("argument-list-wrapping", expressions::check_arguments),
    ("binary-expression-wrapping", expressions::check_binary),
    ("chain-method-continuation", expressions::check_chains),
    ("chain-wrapping", expressions::check_operators),
    ("comment-wrapping", marks::check_block_comments),
    ("enum-wrapping", blocks::check_enums),
    ("function-literal", expressions::check_lambdas),
    ("if-else-bracing", branches::check_if_braces),
    ("if-else-wrapping", branches::check_layout),
    ("kdoc-wrapping", marks::check_docs),
    (
        "mixed-condition-operators",
        expressions::check_mixed_conditions,
    ),
    (
        "multiline-expression-wrapping",
        expressions::check_multiline,
    ),
    ("multiline-if-else", branches::check_multiline_if),
    ("multiline-loop", branches::check_loops),
    ("no-line-break-after-else", branches::check_else),
    (
        "no-line-break-before-assignment",
        expressions::check_assignments,
    ),
    ("statement-wrapping", blocks::check_statements),
    ("string-template-indent", expressions::check_strings),
    ("when-entry-bracing", blocks::check_whens),
    ("wrapping", blocks::check_wrapping),
];

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    let boxed = |(id, check)| -> Box<dyn Rule> { Box::new(TreeRule { id, check }) };
    RULES.into_iter().map(boxed).collect()
}
