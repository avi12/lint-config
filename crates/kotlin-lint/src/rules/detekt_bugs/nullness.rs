//! `UnnecessaryNotNullOperator` and `UnnecessarySafeCall`: `!!` and `?.` on a value the file proves is
//! not `null`.

use super::TreeCheck;
use super::names::FileNames;
use super::node::{first, operator};
use super::types;
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

pub(super) struct UnnecessaryNotNullOperator;

pub(super) struct UnnecessarySafeCall;

fn is_never_null<'t>(names: &FileNames<'t>, expression: Psi<'t>) -> bool {
    types::inferred(names, expression).is_some_and(|found| !found.is_nullable)
}

impl TreeCheck for UnnecessaryNotNullOperator {
    const NAME: &'static str = "UnnecessaryNotNullOperator";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for node in tree.all(Kind::PostfixExpression) {
            if operator(node) != Some(Kind::ExclExcl) {
                continue;
            }
            let names = names.get_or_insert_with(|| FileNames::read(tree));
            if first(node).is_some_and(|operand| is_never_null(names, operand)) {
                report.report_at(
                    node.start(),
                    format!(
                        "{} contains an unnecessary not-null (!!) operators",
                        node.text()
                    ),
                );
            }
        }
    }
}

impl TreeCheck for UnnecessarySafeCall {
    const NAME: &'static str = "UnnecessarySafeCall";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for node in tree.all(Kind::SafeAccessExpression) {
            let names = names.get_or_insert_with(|| FileNames::read(tree));
            if first(node).is_some_and(|receiver| is_never_null(names, receiver)) {
                report.report_at(
                    node.start(),
                    format!("{} contains an unnecessary safe call operator", node.text()),
                );
            }
        }
    }
}
