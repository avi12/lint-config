//! The complexity family of detekt rules: size, nesting and branching of what the code declares.

mod cognitive;
mod conditions;
mod cyclomatic;
mod long_method;
mod nesting;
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
        Box::new(conditions::ComplexCondition::new(config)),
        Box::new(nesting::NestedBlockDepth::new(config)),
        Box::new(cyclomatic::CyclomaticComplexMethod::new(config)),
        Box::new(cognitive::CognitiveComplexMethod::new(config)),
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
        if is_sound(file) {
            self.0.check(file, report);
        }
    }
}

/// Whether the tree is one the rules can count over: no parse error, no class body the grammar
/// read as the trailing lambda of a delegate (`: Base by field {`) and no call with explicit type
/// arguments it read as a comparison that is not a lambda call (`Action.run<Error> { }` is read back).
fn is_sound(file: &SourceFile) -> bool {
    let root = file.root();
    if root.has_error() {
        return false;
    }
    let mut is_sound = true;
    util::walk(root, |node| {
        let is_broken = match node.kind() {
            "explicit_delegation" => has_trailing_lambda(node),
            "binary_expression" => is_unreadable_comparison(file, node),
            _ => false,
        };
        is_sound &= !is_broken;
        is_sound
    });
    is_sound
}

fn has_trailing_lambda(delegation: Node<'_>) -> bool {
    let mut is_found = false;
    util::walk(delegation, |node| {
        is_found |= node.kind() == "annotated_lambda";
        !is_found && node.kind() != "value_arguments"
    });
    is_found
}

/// `name<Type> { }` parsed as `(name < Type) > { }` is read back as the call it is; a `<` and `>`
/// that join anything else the grammar made of a call are not.
fn is_unreadable_comparison(file: &SourceFile, node: Node<'_>) -> bool {
    let operator_of = |binary: Node<'_>| {
        binary
            .child_by_field_name("operator")
            .map(|operator| file.text_of(operator))
    };
    let Some(left) = node.child_by_field_name("left") else {
        return false;
    };
    let is_chain = operator_of(node) == Some(">")
        && left.kind() == "binary_expression"
        && operator_of(left) == Some("<");
    is_chain && !util::is_misread_call(file, node)
}
