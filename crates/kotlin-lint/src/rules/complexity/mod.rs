//! The complexity family of detekt rules: size, nesting and branching of what the code declares.

mod long_method;
mod params;
mod size;
mod util;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;
use tree_sitter::Node;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let rules: Vec<Box<dyn Rule>> = vec![
        Box::new(long_method::LongMethod::new(config)),
        Box::new(params::LongParameterList::new(config)),
        Box::new(size::TooManyFunctions::new(config)),
        Box::new(size::LargeClass::new(config)),
    ];
    rules
        .into_iter()
        .map(|rule| -> Box<dyn Rule> { Box::new(OnSoundTrees(rule)) })
        .collect()
}

/// Runs a rule only on a file whose tree parsed cleanly: the grammar turns a soft keyword used as a
/// name (`open`, `data`) into a broken tree, and counting over one would report what is not there.
struct OnSoundTrees(Box<dyn Rule>);

impl Rule for OnSoundTrees {
    fn id(&self) -> &'static str {
        self.0.id()
    }

    fn tool(&self) -> Tool {
        self.0.tool()
    }

    fn is_detekt_default_active(&self) -> bool {
        self.0.is_detekt_default_active()
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if is_sound(file.root()) {
            self.0.check(file, report);
        }
    }
}

/// Whether the tree is one the rules can count over: no parse error, and no class body the grammar
/// read as the trailing lambda of a delegate (`: Base by field {`).
fn is_sound(root: Node<'_>) -> bool {
    if root.has_error() {
        return false;
    }
    !util::all_of_kind(root, "explicit_delegation")
        .into_iter()
        .any(has_trailing_lambda)
}

fn has_trailing_lambda(delegation: Node<'_>) -> bool {
    let mut is_found = false;
    util::walk(delegation, |node| {
        is_found |= node.kind() == "annotated_lambda";
        !is_found && node.kind() != "value_arguments"
    });
    is_found
}
