//! `UnusedPrivateProperty`: private properties, constructor parameters, loop variables and locals never read.
//!
//! detekt goes by names alone here: one read anywhere in the file uses every declaration of that name.

use std::collections::HashSet;

use super::names::AllowedNames;
use super::references::{is_in_header, references};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::psi::{Kind, Psi, tree_of, unquoted};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_ALLOWED: &str = "(_|ignored|expected|serialVersionUID)";

/// Classes whose constructor parameters are their contract.
const OPAQUE_CLASS_MODIFIERS: [&str; 4] = ["data", "value", "inline", "expect"];

/// Reports the declarations only their own file can read and that it does not.
pub(super) struct UnusedPrivateProperty {
    allowed: AllowedNames,
}

impl UnusedPrivateProperty {
    pub(super) fn new(config: &Config) -> Self {
        Self {
            allowed: AllowedNames::from_config(config, "UnusedPrivateProperty", DEFAULT_ALLOWED),
        }
    }
}

impl Rule for UnusedPrivateProperty {
    fn id(&self) -> &'static str {
        "UnusedPrivateProperty"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let Some(tree) = tree_of(file) else {
            return;
        };
        let mut read = None;
        for declaration in tree.nodes().filter(|node| is_private_value(*node)) {
            let Some(leaf) = declaration.name() else {
                continue;
            };
            let name = unquoted(leaf.text());
            let names = read.get_or_insert_with(|| {
                references(&tree)
                    .filter(|reference| !is_in_header(*reference))
                    .map(|reference| unquoted(reference.text()))
                    .collect::<HashSet<&str>>()
            });
            if self.allowed.contains(name) || names.contains(name) {
                continue;
            }
            report.report_at(
                leaf.start(),
                format!("Private property `{name}` is unused."),
            );
        }
    }
}

/// Whether the node declares a value nothing outside the file can read.
fn is_private_value(node: Psi<'_>) -> bool {
    match node.kind() {
        Kind::Property => {
            let is_member = node.is_in(Kind::ClassBody) || node.is_in(Kind::File);
            !is_member || node.has_modifier("private")
        }
        Kind::ValueParameter => is_private_parameter(node),
        // `for ((key, value) in map)`
        Kind::DestructuringDeclarationEntry => {
            node.parent()
                .and_then(Psi::parent)
                .is_some_and(|parameter| {
                    parameter.kind() == Kind::ValueParameter && parameter.is_in(Kind::For)
                })
        }
        _ => false,
    }
}

fn is_private_parameter(parameter: Psi<'_>) -> bool {
    let Some(above) = parameter.parent() else {
        return false;
    };
    if above.kind() == Kind::For {
        return true;
    }
    let Some(owner) = above.parent() else {
        return false;
    };
    match owner.kind() {
        Kind::SecondaryConstructor => true,
        Kind::PrimaryConstructor => {
            let is_plain = parameter.child(Kind::ValKeyword).is_none()
                && parameter.child(Kind::VarKeyword).is_none();
            let is_checked =
                parameter.has_modifier("private") || (is_plain && !owner.has_modifier("actual"));
            let is_opaque = owner.parent().is_some_and(|class| {
                OPAQUE_CLASS_MODIFIERS
                    .iter()
                    .any(|word| class.has_modifier(word))
            });
            is_checked && !is_opaque
        }
        _ => false,
    }
}
