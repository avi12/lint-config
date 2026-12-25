//! `UnusedPrivateMember`: a private function its file never names, or an overload no call fits.
//!
//! detekt goes by the name alone, except among functions that share one, where it resolves each call. Here such a call
//! counts for every overload that takes as many arguments, so what is reported is unused whatever the types are.

use std::collections::BTreeMap;

use super::names::AllowedNames;
use super::references::references;
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::psi::{Kind, Psi, Tree, tree_of, unquoted};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Reports private functions nothing in the file uses.
pub(super) struct UnusedPrivateMember {
    allowed: AllowedNames,
}

impl UnusedPrivateMember {
    pub(super) fn new(config: &Config) -> Self {
        Self {
            allowed: AllowedNames::from_config(config, "UnusedPrivateMember", ""),
        }
    }

    /// The private functions of the file by name.
    fn declared<'t>(&self, tree: &'t Tree) -> BTreeMap<&'t str, Vec<Psi<'t>>> {
        let mut found: BTreeMap<&str, Vec<Psi<'_>>> = BTreeMap::new();
        for function in tree.all(Kind::Fun) {
            let Some(name) = function.name() else {
                continue;
            };
            let name = unquoted(name.text());
            let is_checked = function.has_modifier("private")
                && !is_in_interface(function)
                && !self.allowed.contains(name);
            if is_checked {
                found.entry(name).or_default().push(function);
            }
        }
        found
    }
}

impl Rule for UnusedPrivateMember {
    fn id(&self) -> &'static str {
        "UnusedPrivateMember"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let Some(tree) = tree_of(file) else {
            return;
        };
        for (name, functions) in self.declared(&tree) {
            // An operator can be called without its name
            if functions
                .iter()
                .any(|function| function.has_modifier("operator"))
            {
                continue;
            }
            let uses: Vec<Psi<'_>> = references(&tree)
                .filter(|reference| unquoted(reference.text()) == name)
                .collect();
            let is_overloaded = functions.len() > 1;
            for function in functions {
                let is_used = uses
                    .iter()
                    .any(|reference| !is_overloaded || can_call(*reference, function));
                let Some(leaf) = function.name().filter(|_| !is_used) else {
                    continue;
                };
                report.report_at(
                    leaf.start(),
                    format!("Private function `{name}` is unused."),
                );
            }
        }
    }
}

/// Whether the closest class around the function is an interface; objects do not count.
fn is_in_interface(function: Psi<'_>) -> bool {
    function
        .owners()
        .find(|owner| owner.kind() != Kind::ObjectDeclaration)
        .is_some_and(|owner| owner.child(Kind::InterfaceKeyword).is_some())
}

fn children(node: Option<Psi<'_>>, kind: Kind) -> impl Iterator<Item = Psi<'_>> {
    node.into_iter()
        .flat_map(Psi::children)
        .filter(move |child| child.kind() == kind)
}

/// Whether the use `reference` of its name may mean `function`, going by the number and names of the arguments.
fn can_call(reference: Psi<'_>, function: Psi<'_>) -> bool {
    let Some(expression) = reference.parent() else {
        return true;
    };
    let call = expression
        .parent()
        .filter(|parent| parent.kind() == Kind::CallExpression);
    let Some(call) = call.filter(|_| expression.prev().is_none()) else {
        return true;
    };
    let parameters = function.child(Kind::ValueParameterList);
    let has_vararg =
        children(parameters, Kind::ValueParameter).any(|one| one.has_modifier("vararg"));
    if has_vararg {
        return true;
    }
    let total = children(parameters, Kind::ValueParameter).count();
    let optional = children(parameters, Kind::ValueParameter)
        .filter(|parameter| parameter.child(Kind::Assign).is_some())
        .count();
    let arguments = call.child(Kind::ValueArgumentList);
    let passed = children(arguments, Kind::ValueArgument).count()
        + children(Some(call), Kind::LambdaArgument).count();
    let has_all_names = children(arguments, Kind::ValueArgument)
        .filter_map(|argument| argument.child(Kind::ValueArgumentName))
        .all(|name| {
            children(parameters, Kind::ValueParameter)
                .filter_map(Psi::name)
                .any(|declared| unquoted(declared.text()) == unquoted(name.text()))
        });
    has_all_names && (total - optional..=total).contains(&passed)
}
