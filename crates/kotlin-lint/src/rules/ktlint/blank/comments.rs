//! The rules about comments themselves.

use crate::rules::Report;
use crate::rules::format::layout::newlines;
use crate::rules::psi::{Kind, Psi, Tree};

/// The three comments ktlint tells apart.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Style {
    Line,
    Block,
    Doc,
}

impl Style {
    /// `None` when `kind` is no comment.
    const fn from_kind(kind: Kind) -> Option<Self> {
        match kind {
            Kind::EolComment => Some(Self::Line),
            Kind::BlockComment => Some(Self::Block),
            Kind::DocComment => Some(Self::Doc),
            _ => None,
        }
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

/// `no-consecutive-comments`.
pub(super) fn no_consecutive(tree: &Tree, report: &mut Report<'_>) {
    for comment in tree.nodes().filter(|node| node.kind().is_comment()) {
        let previous = comment.leaves_before().find(|leaf| !leaf.is_space());
        let styles = previous
            .and_then(|leaf| Style::from_kind(leaf.kind()))
            .zip(Style::from_kind(comment.kind()));
        let Some((previous, style)) = styles else {
            continue;
        };
        let breaks = comment
            .prev_leaf()
            .filter(|leaf| leaf.is_space())
            .map_or(0, |space| newlines(space.text()));
        if let Some(reason) = style.complaint_after(previous, breaks) {
            report.report_at(
                comment.start(),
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
pub(super) fn no_single_line_block(tree: &Tree, report: &mut Report<'_>) {
    for comment in tree.all(Kind::BlockComment) {
        let after = comment.leaves_after().find(|leaf| !leaf.is_inline_space());
        let is_last = after.is_none_or(Psi::is_newline_space);
        if is_last && !comment.has_newline() {
            report.report_at(
                comment.start(),
                "Replace the block comment with an EOL comment",
            );
        }
    }
}

/// `block-comment-initial-star-alignment`: each line's star one space in from the line the comment starts on.
pub(super) fn initial_star_alignment(tree: &Tree, report: &mut Report<'_>) {
    for comment in tree.all(Kind::BlockComment) {
        let indent = indent_before(tree.text(), comment.start());
        let mut offset = comment.start();
        for line in comment.text().split_inclusive('\n') {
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
