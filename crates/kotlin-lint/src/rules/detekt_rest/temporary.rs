//! `UnnecessaryTemporaryInstantiation`: `Integer(1).toString()` and its like.

use super::syntax;
use crate::finding::Tool;
use crate::rules::psi::{self, Kind, Psi};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const WRAPPERS: [&str; 7] = [
    "Boolean", "Byte", "Short", "Integer", "Long", "Float", "Double",
];

/// Flags a wrapper built only to be turned into text.
pub(super) struct UnnecessaryTemporaryInstantiation;

/// Whether `.toString()` follows the call with nothing in between, as detekt looks for it.
fn is_only_printed(call: Psi<'_>) -> bool {
    call.next()
        .filter(|dot| matches!(dot.kind(), Kind::Dot | Kind::SafeAccess))
        .and_then(Psi::next)
        .is_some_and(|selector| selector.text() == "toString()")
}

impl Rule for UnnecessaryTemporaryInstantiation {
    fn id(&self) -> &'static str {
        "UnnecessaryTemporaryInstantiation"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if !file.text.contains("toString") {
            return;
        }
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        for call in tree.all(Kind::CallExpression) {
            let is_wrapper = syntax::callee(call).is_some_and(|name| WRAPPERS.contains(&name));
            // detekt does not look inside the arguments and lambdas of another call
            let is_nested = call
                .ancestors()
                .any(|above| above.kind() == Kind::CallExpression);
            if is_wrapper && !is_nested && is_only_printed(call) {
                report.report_at(
                    call.start(),
                    "A temporary object is instantiated only to be turned into a string.",
                );
            }
        }
    }
}
