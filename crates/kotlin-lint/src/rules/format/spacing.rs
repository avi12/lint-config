//! `no-multi-spaces`.

use super::layout::{Layout, OpaqueKind, is_space, run_after};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const MESSAGE: &str = "Unnecessary long whitespace";

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(NoMultiSpaces)]
}

struct NoMultiSpaces;

impl Rule for NoMultiSpaces {
    fn id(&self) -> &'static str {
        "no-multi-spaces"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let layout = Layout::new(file);
        for run in layout.whitespace() {
            let text = file.text.get(run.clone()).unwrap_or_default();
            if first_line_width(text) > 1 {
                report.report_at(run.start + 1, MESSAGE);
            }
        }
        for piece in &layout.opaque {
            let text = file.text.get(piece.range.clone()).unwrap_or_default();
            if piece.kind == OpaqueKind::Comment && is_kdoc(text) {
                check_kdoc(text, piece.range.start, report);
            }
        }
    }
}

/// How much of `text` comes before its first line break.
fn first_line_width(text: &str) -> usize {
    text.find(['\r', '\n']).unwrap_or(text.len())
}

/// Whether the comment `text` is a `KDoc`.
pub(super) fn is_kdoc(text: &str) -> bool {
    text.starts_with("/**") && text != "/**/"
}

/// In a `KDoc` only the spaces after a tag's name and those that end a line stand apart from the text.
fn check_kdoc(text: &str, start: usize, report: &mut Report<'_>) {
    let mut offset = start;
    for line in text.split_inclusive('\n') {
        let body = line.trim_end_matches(['\n', '\r']);
        let has_line_end = body.len() < line.len();
        let content = body
            .trim_start_matches(is_space)
            .trim_start_matches(['/', '*'])
            .trim_start_matches(is_space);
        let tag_width = if content.starts_with('@') {
            content.find(is_space)
        } else {
            None
        };
        let kept = body.trim_end_matches(is_space).len();
        let is_text = kept > 0;
        if let Some(width) = tag_width {
            let after = body.len() - content.len() + width;
            let is_inside = after < kept;
            if is_inside && run_after(body, after).len() > 1 {
                report.report_at(offset + after + 1, MESSAGE);
            }
        }
        if has_line_end && is_text && body.len() - kept > 1 {
            report.report_at(offset + kept + 1, MESSAGE);
        }
        offset += line.len();
    }
}
