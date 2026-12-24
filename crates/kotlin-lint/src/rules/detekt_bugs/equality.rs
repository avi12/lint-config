//! `AvoidReferentialEquality`: `===` and `!==` with a left side of a forbidden type, which is `String`
//! unless the config says otherwise.

use super::TreeCheck;
use super::names::FileNames;
use super::node::{first, operator};
use super::types::{self, SCALARS};
use crate::config::Config;
use crate::pattern::Pattern;
use crate::rules::Report;
use crate::rules::psi::{Kind, Tree};

pub(super) struct AvoidReferentialEquality {
    /// The bare names of the types that must not be compared this way.
    forbidden: Vec<&'static str>,
}

impl AvoidReferentialEquality {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("AvoidReferentialEquality");
        let mut globs = rule
            .as_ref()
            .map_or_else(Vec::new, |found| found.strings("forbiddenTypePatterns"));
        if globs.is_empty() {
            globs.push("kotlin.String");
        }
        let patterns: Vec<Pattern> = globs
            .iter()
            .map(|glob| {
                let regex = glob.replace('.', r"\.").replace('*', ".*");
                Pattern::new(&format!("^{regex}$"))
            })
            .collect();
        let forbidden = SCALARS
            .into_iter()
            .filter(|name| {
                let full = format!("kotlin.{name}");
                patterns.iter().any(|pattern| pattern.matches_in(&full))
            })
            .collect();
        Self { forbidden }
    }
}

impl TreeCheck for AvoidReferentialEquality {
    const NAME: &'static str = "AvoidReferentialEquality";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for node in tree.all(Kind::BinaryExpression) {
            if !matches!(operator(node), Some(Kind::EqEqEq | Kind::ExclEqEq)) {
                continue;
            }
            let names = names.get_or_insert_with(|| FileNames::read(tree));
            let is_forbidden = first(node)
                .and_then(|left| types::inferred(names, left))
                .is_some_and(|found| self.forbidden.contains(&found.name));
            if is_forbidden {
                report.report_at(
                    node.start(),
                    "Checking referential equality may lead to unwanted results.",
                );
            }
        }
    }
}
