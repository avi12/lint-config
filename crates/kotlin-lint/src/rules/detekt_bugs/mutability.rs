//! `DoubleMutabilityForCollection`: a `var` whose type is a mutable collection.

use super::TreeCheck;
use super::names::FileNames;
use super::node::name_of;
use super::types;
use crate::config::Config;
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// The names a property's type may have, with the full names the config lists.
const MUTABLE: [(&str, &str); 8] = [
    ("MutableList", "kotlin.collections.MutableList"),
    ("MutableMap", "kotlin.collections.MutableMap"),
    ("MutableSet", "kotlin.collections.MutableSet"),
    ("ArrayList", "java.util.ArrayList"),
    ("LinkedHashSet", "java.util.LinkedHashSet"),
    ("HashSet", "java.util.HashSet"),
    ("LinkedHashMap", "java.util.LinkedHashMap"),
    ("HashMap", "java.util.HashMap"),
];

pub(super) struct DoubleMutabilityForCollection {
    types: Vec<(&'static str, &'static str)>,
}

impl DoubleMutabilityForCollection {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("DoubleMutabilityForCollection");
        let listed = rule
            .as_ref()
            .map_or_else(Vec::new, |found| found.strings("mutableTypes"));
        let types = MUTABLE
            .into_iter()
            .filter(|(_, full)| listed.is_empty() || listed.contains(full))
            .collect();
        Self { types }
    }
}

impl TreeCheck for DoubleMutabilityForCollection {
    const NAME: &'static str = "DoubleMutabilityForCollection";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for property in tree.all(Kind::Property) {
            let Some(keyword) = property.child(Kind::VarKeyword) else {
                continue;
            };
            let names = names.get_or_insert_with(|| FileNames::read(tree));
            let found = types::declared(names, property)
                .and_then(|found| self.types.iter().find(|(name, _)| *name == found.name));
            let Some((_, full)) = found else {
                continue;
            };
            let start = property
                .child(Kind::ModifierList)
                .map_or_else(|| keyword.start(), Psi::start);
            report.report_at(
                start,
                format!(
                    "Variable {} is declared as `var` with a mutable type {full}. Consider using `val` or an immutable collection or value type",
                    name_of(property).unwrap_or_default()
                ),
            );
        }
    }
}
