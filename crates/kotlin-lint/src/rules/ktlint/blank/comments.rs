//! The rules about comments themselves.

use tree_sitter::Node;

use super::family::{end_of, is_comment, is_kdoc};
use crate::rules::Report;
use crate::rules::format::layout::{is_blank, newlines, run_after};
use crate::rules::format::walk::each_family;
use crate::source::SourceFile;

/// The three comments ktlint tells apart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Line,
    Block,
    Doc,
}

impl Style {
    fn kind_of(file: &SourceFile, node: Node<'_>) -> Self {
        if is_kdoc(file, node) {
            return Self::Doc;
        }
        if node.kind() == "line_comment" {
            return Self::Line;
        }
        Self::Block
    }

    fn name(self) -> &'static str {
        match self {
            Self::Line => "an EOL comment",
            Self::Block => "a block comment",
            Self::Doc => "a KDoc",
        }
    }

    /// What ktlint adds to its complaint when `self` stands after `previous` with `breaks` line breaks between them;
    /// `None` when it has none.
    fn complaint_after(self, previous: Self, breaks: usize) -> Option<&'static str> {
        match (previous, self) {
            (Self::Doc, Self::Doc) | (Self::Block, Self::Block) => Some(""),
            (Self::Doc, _) => {
                Some(". Reversed order is allowed though when separated by a newline.")
            }
            (Self::Line, Self::Line) => None,
            _ => (breaks < 2).then_some(" unless separated by a blank line"),
        }
    }
}

/// The comments of `file` in source order.
fn comments_of(file: &SourceFile) -> Vec<Node<'_>> {
    let mut found = Vec::new();
    each_family(file.root(), &mut |parent, children| {
        // the parser finds comments in strings such as "src/**/*.kt"
        let is_string = parent.kind().ends_with("string_literal");
        if !is_string {
            found.extend(children.iter().copied().filter(|child| is_comment(*child)));
        }
    });
    // a parent is visited before its children, so the comments do not come in source order
    found.sort_unstable_by_key(Node::start_byte);
    found
}

/// `no-consecutive-comments`.
pub(super) fn no_consecutive(file: &SourceFile, report: &mut Report<'_>) {
    for pair in comments_of(file).windows(2) {
        let [before, comment] = pair else {
            continue;
        };
        let gap = file
            .text
            .get(end_of(file, *before)..comment.start_byte())
            .unwrap_or_default();
        if !is_blank(gap) {
            continue;
        }
        let previous = Style::kind_of(file, *before);
        let style = Style::kind_of(file, *comment);
        if let Some(reason) = style.complaint_after(previous, newlines(gap)) {
            report.report_at(
                comment.start_byte(),
                format!(
                    "{} may not be preceded by {}{reason}",
                    style.name(),
                    previous.name()
                ),
            );
        }
    }
}

/// `no-single-line-block-comment`: a block comment on one line that ends it.
pub(super) fn no_single_line_block(file: &SourceFile, report: &mut Report<'_>) {
    for comment in comments_of(file) {
        let is_checked =
            Style::kind_of(file, comment) == Style::Block && !file.text_of(comment).contains('\n');
        if !is_checked {
            continue;
        }
        let run = run_after(&file.text, comment.end_byte());
        let is_last =
            run.end == file.text.len() || file.text.get(run).is_some_and(|gap| gap.contains('\n'));
        if is_last {
            report.report_at(
                comment.start_byte(),
                "Replace the block comment with an EOL comment",
            );
        }
    }
}

/// `block-comment-initial-star-alignment`: each line's star one space in from the line the comment starts on.
pub(super) fn initial_star_alignment(file: &SourceFile, report: &mut Report<'_>) {
    for comment in comments_of(file) {
        if Style::kind_of(file, comment) != Style::Block {
            continue;
        }
        let indent = indent_before(&file.text, comment.start_byte());
        let mut offset = comment.start_byte();
        for line in file.text_of(comment).split_inclusive('\n') {
            let width = line.len() - line.trim_start_matches([' ', '\t']).len();
            let (prefix, content) = line.split_at_checked(width).unwrap_or_default();
            let is_starred = width > 0 && content.starts_with('*');
            if is_starred && prefix.strip_suffix(' ') != Some(indent) {
                report.report_at(
                    offset + width + 1,
                    "Initial star should align with start of block comment",
                );
            }
            offset += line.len();
        }
    }
}

/// The indent of the line that holds `offset` (none on the first line of a file).
fn indent_before(text: &str, offset: usize) -> &str {
    let before = text.get(..offset).unwrap_or_default();
    let Some((_, line)) = before.rsplit_once('\n') else {
        return "";
    };
    let width = line.len() - line.trim_start_matches([' ', '\t']).len();
    line.get(..width).unwrap_or_default()
}
