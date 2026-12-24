//! `SpreadOperator`: `*array` in a call, which copies the array.

use super::syntax;
use crate::finding::Tool;
use crate::rules::psi::{self, Kind, Psi};
use crate::rules::style::shared::is_test_path;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The standard functions whose new array the compiler passes on without a copy.
const ARRAY_BUILDERS: [&str; 15] = [
    "arrayOf",
    "arrayOfNulls",
    "emptyArray",
    "booleanArrayOf",
    "byteArrayOf",
    "charArrayOf",
    "shortArrayOf",
    "intArrayOf",
    "longArrayOf",
    "floatArrayOf",
    "doubleArrayOf",
    "ubyteArrayOf",
    "ushortArrayOf",
    "uintArrayOf",
    "ulongArrayOf",
];

/// Flags a spread argument unless what is spread is a fresh array.
pub(super) struct SpreadOperator;

/// Whether the call makes a new array: a builder, or a constructor such as `IntArray(..)`.
fn is_fresh(call: Psi<'_>, is_foreign: bool) -> bool {
    syntax::callee(call).is_some_and(|name| {
        name.starts_with(char::is_uppercase) || (!is_foreign && ARRAY_BUILDERS.contains(&name))
    })
}

/// Whether `name`, read at `node`, is a `vararg` parameter of a declaration around it.
fn is_vararg_parameter(node: Psi<'_>, name: &str) -> bool {
    node.ancestors().any(|above| {
        above
            .child(Kind::PrimaryConstructor)
            .unwrap_or(above)
            .child(Kind::ValueParameterList)
            .is_some_and(|list| {
                list.children().any(|parameter| {
                    syntax::name_of(parameter) == Some(name)
                        && syntax::has_modifier(parameter, "vararg")
                })
            })
    })
}

/// Whether spreading `value` may skip the copy.
fn is_spared(value: Psi<'_>) -> bool {
    // detekt judges the call itself, not one in parentheses
    match value.kind() {
        Kind::CallExpression => is_fresh(value, false),
        Kind::Parenthesized => is_spared(syntax::unwrapped(value)),
        Kind::ReferenceExpression => is_vararg_parameter(value, syntax::unquoted(value.text())),
        Kind::CollectionLiteralExpression => true,
        _ => syntax::qualified_parts(value).is_some_and(|(receiver, selector)| {
            selector.kind() == Kind::CallExpression
                && is_fresh(selector, receiver.text() != "kotlin")
        }),
    }
}

impl Rule for SpreadOperator {
    fn id(&self) -> &'static str {
        "SpreadOperator"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        // detekt's default config leaves test sources out
        if is_test_path(&file.path) {
            return;
        }
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        for argument in tree.all(Kind::ValueArgument) {
            let is_spread = argument.children().any(|child| child.text() == "*");
            let list = argument
                .parent()
                .filter(|list| list.kind() == Kind::ValueArgumentList);
            let (true, Some(list)) = (is_spread, list) else {
                continue;
            };
            let Some(value) = argument.children().filter(|child| child.is_code()).last() else {
                continue;
            };
            let is_in_annotation = argument
                .ancestors()
                .any(|above| above.kind() == Kind::AnnotationEntry);
            if !is_in_annotation && !is_spared(value) {
                report.report_at(
                    list.start(),
                    "In most cases using a spread operator causes a full copy of the array to be created.",
                );
            }
        }
    }
}
