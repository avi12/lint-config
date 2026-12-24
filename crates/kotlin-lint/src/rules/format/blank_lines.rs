//! Blank lines that must not open a body or close a block.

use tree_sitter::Node;

use super::layout::{advance, newlines, run_after, second_line_break};
use super::walk::{each_node, is_class_body};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(Opening {
            id: "no-empty-first-line-in-class-body",
            body: Body::Class,
            message: "Class body should not start with blank line",
        }),
        Box::new(Opening {
            id: "no-empty-first-line-in-method-block",
            body: Body::InFunction,
            message: "First line in a method block should not be empty",
        }),
        Box::new(NoBlankLineBeforeRbrace),
    ]
}

/// Which braces a rule about opening lines looks at.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    /// The body of a class, an object or an enum class.
    Class,
    /// Any other braces inside a function, as deep as they are.
    InFunction,
}

/// Braces that open with a blank line.
struct Opening {
    id: &'static str,
    body: Body,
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
        let mut function_end = 0;
        each_node(file.root(), &mut |node| {
            if matches!(node.kind(), "function_declaration" | "anonymous_function") {
                function_end = function_end.max(node.end_byte());
            }
            if node.kind() != "{" {
                return;
            }
            let run = run_after(&file.text, node.end_byte());
            let gap = file.text.get(run.clone()).unwrap_or_default();
            if newlines(gap) < 2 {
                return;
            }
            let is_class = node.parent().is_some_and(is_class_body);
            let is_wanted = match self.body {
                Body::Class => is_class,
                Body::InFunction => !is_class && node.start_byte() < function_end,
            };
            if is_wanted {
                report.report_at(advance(&file.text, run.start, 1), self.message);
            }
        });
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
        each_node(file.root(), &mut |node| {
            // the brace that ends a string template is another token to ktlint
            if node.kind() != "}" || node.parent().is_some_and(is_interpolation) {
                return;
            }
            let run = super::layout::run_before(&file.text, node.start_byte());
            let gap = file.text.get(run.clone()).unwrap_or_default();
            if let Some(second) = second_line_break(gap, run.start) {
                report.report_at(second, "Unexpected blank line(s) before \"}\"");
            }
        });
    }
}

fn is_interpolation(node: Node<'_>) -> bool {
    node.kind() == "interpolation"
}
