//! `UnsafeCallOnNullableType`: every `!!`. On a type that is not nullable the compiler already warns.

use crate::finding::Tool;
use crate::rules::approx::scan::walk;
use crate::rules::style::shared::is_test_path;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Reports each `!!`.
pub(super) struct UnsafeCallOnNullableType;

impl Rule for UnsafeCallOnNullableType {
    fn id(&self) -> &'static str {
        "UnsafeCallOnNullableType"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if is_test_path(&file.path) {
            return;
        }
        walk(file.root(), &mut |node| {
            if node.kind() == "unary_expression" && file.text_of(node).ends_with("!!") {
                report.report_at(
                    node.start_byte(),
                    "Calling !! on a nullable type will throw a NullPointerException at runtime in case the value is null. It should be avoided.",
                );
            }
        });
    }
}
