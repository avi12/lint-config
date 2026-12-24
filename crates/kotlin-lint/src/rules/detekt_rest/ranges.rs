//! `ForEachOnRange`: `forEach` on a range, which a `for` loop does without a lambda.

use super::syntax;
use crate::finding::Tool;
use crate::rules::psi::{self, Kind, Psi};
use crate::rules::style::shared::is_test_path;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const RANGE_OPERATORS: [&str; 4] = ["..", "..<", "until", "downTo"];
const RANGE_FUNCTIONS: [&str; 3] = ["rangeTo", "until", "downTo"];

/// Flags `forEach` on a range or on a chain that starts from one.
pub(super) struct ForEachOnRange;

/// Whether the expression is a range or a chain of calls on one.
fn starts_from_range(expression: Psi<'_>) -> bool {
    let node = syntax::unwrapped(expression);
    if node.kind() == Kind::BinaryExpression {
        let Some(operator) = node.child(Kind::OperationReference) else {
            return false;
        };
        let is_step = operator.text() == "step";
        return RANGE_OPERATORS.contains(&operator.text())
            || (is_step && node.first_child().is_some_and(starts_from_range));
    }
    syntax::qualified_parts(node).is_some_and(|(receiver, selector)| {
        syntax::callee(selector).is_some_and(|name| RANGE_FUNCTIONS.contains(&name))
            || starts_from_range(receiver)
    })
}

impl Rule for ForEachOnRange {
    fn id(&self) -> &'static str {
        "ForEachOnRange"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        // detekt's default config leaves test sources out
        if is_test_path(&file.path) || !file.text.contains("forEach") {
            return;
        }
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        for call in tree.all(Kind::CallExpression) {
            if syntax::callee(call) != Some("forEach") {
                continue;
            }
            let Some(receiver) = syntax::receiver_of(call) else {
                continue;
            };
            if starts_from_range(receiver) {
                report.report_at(
                    syntax::unwrapped(receiver).start(),
                    "Using the forEach method on ranges has a heavy performance cost.",
                );
            }
        }
    }
}
