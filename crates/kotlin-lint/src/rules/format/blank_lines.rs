//! Blank lines that must not open a body or close a block.

use super::walk::each_node;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(Opening {
            id: "no-empty-first-line-in-class-body",
            kinds: &["class_body", "enum_class_body"],
            message: "Class body should not start with blank line",
        }),
        Box::new(Opening {
            id: "no-empty-first-line-in-method-block",
            kinds: &["block", "lambda_literal"],
            message: "First line in a method block should not be empty",
        }),
        Box::new(NoBlankLineBeforeRbrace),
    ]
}

/// The offset of the first blank line in `gap` (a run of whitespace starting at `from`), if it holds one.
fn first_blank_line(gap: &str, from: usize) -> Option<usize> {
    let first_newline = gap.find('\n')?;
    let after = gap.get(first_newline + 1..)?;
    after.contains('\n').then_some(from + first_newline + 1)
}

/// A body whose opening brace is followed by a blank line.
struct Opening {
    id: &'static str,
    kinds: &'static [&'static str],
    message: &'static str,
}

impl Rule for Opening {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let mut offsets = Vec::new();
        each_node(file.root(), &mut |node| {
            let Some(open) = node.child(0).filter(|child| child.kind() == "{") else {
                return;
            };
            let is_method = node
                .parent()
                .is_some_and(|parent| parent.kind() == "function_body");
            let is_wanted =
                self.kinds.contains(&node.kind()) && (node.kind() != "block" || is_method);
            if !is_wanted {
                return;
            }
            let Some(next) = open.next_sibling() else {
                return;
            };
            let gap = file
                .text
                .get(open.end_byte()..next.start_byte())
                .unwrap_or_default();
            let is_blank = gap.trim().is_empty();
            if let Some(offset) = first_blank_line(gap, open.end_byte()).filter(|_| is_blank) {
                offsets.push(offset);
            }
        });
        for offset in offsets {
            report.report_at(offset, self.message);
        }
    }
}

struct NoBlankLineBeforeRbrace;

impl Rule for NoBlankLineBeforeRbrace {
    fn id(&self) -> &'static str {
        "no-blank-line-before-rbrace"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let mut offsets = Vec::new();
        each_node(file.root(), &mut |node| {
            let Some(previous) = node.prev_sibling().filter(|_| node.kind() == "}") else {
                return;
            };
            let gap = file
                .text
                .get(previous.end_byte()..node.start_byte())
                .unwrap_or_default();
            let is_blank = gap.trim().is_empty();
            if let Some(offset) = first_blank_line(gap, previous.end_byte()).filter(|_| is_blank) {
                offsets.push(offset);
            }
        });
        for offset in offsets {
            report.report_at(offset, "Unexpected blank line(s) before \"}\"");
        }
    }
}
