//! `UnusedPrivateMember`: a private function whose name appears nowhere else in its file.

use crate::finding::Tool;
use crate::rules::approx::scan::{has_error, has_modifier, identifier_of, uses, walk};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Reports private functions nothing in the file mentions.
pub(super) struct UnusedPrivateMember;

impl Rule for UnusedPrivateMember {
    fn id(&self) -> &'static str {
        "UnusedPrivateMember"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if has_error(file) {
            return;
        }
        let whole = 0..file.text.len();
        walk(file.root(), &mut |node| {
            if node.kind() != "function_declaration"
                || !has_modifier(file, node, "private")
                || has_modifier(file, node, "operator")
            {
                return;
            }
            let Some(name) = identifier_of(node) else {
                return;
            };
            let text = file.text_of(name);
            if uses(file, whole.clone(), text) <= 1 {
                report.report_at(
                    name.start_byte(),
                    format!("Private function `{text}` is unused."),
                );
            }
        });
    }
}
