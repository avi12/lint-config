//! Rules that read lines: length, trailing spaces, blank lines and the final newline.

use std::ops::Range;

use super::layout::{Layout, OpaqueKind, advance, newlines, run_before, second_line_break};
use super::spacing::is_kdoc;
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(MaxLineLength {
            limit: config.max_line_length(),
        }),
        Box::new(NoTrailingSpaces),
        Box::new(NoConsecutiveBlankLines),
        Box::new(FinalNewline),
    ]
}

/// The byte range of each line, without its line end.
fn lines(text: &str) -> impl Iterator<Item = Range<usize>> {
    text.split_inclusive('\n').scan(0, |offset, line| {
        let start = *offset;
        *offset += line.len();
        Some(start..start + line.trim_end_matches(['\n', '\r']).len())
    })
}

struct MaxLineLength {
    limit: usize,
}

impl Rule for MaxLineLength {
    fn id(&self) -> &'static str {
        "max-line-length"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let text = file.text.as_str();
        let is_short = |line: &Range<usize>| line.len() <= self.limit;
        if lines(text).all(|line| is_short(&line)) {
            return;
        }
        let layout = Layout::new(file);
        for line in lines(text).filter(|line| !is_short(line)) {
            let end = run_before(text, line.end).start;
            let start = line_start(&layout, line.start);
            let is_checked = end > line.start && !is_exempt(file, &layout, line.start, end);
            if is_checked && self.is_exceeded(text.get(start..end).unwrap_or_default()) {
                report.report_at(
                    advance(text, start, self.limit + 1),
                    format!("Exceeded max line length ({})", self.limit),
                );
            }
        }
    }
}

impl MaxLineLength {
    /// Whether the leaves of a line are too long together; ktlint stops at the first line break after the ones they
    /// open with.
    fn is_exceeded(&self, leaves: &str) -> bool {
        leaves
            .trim_start_matches(['\n', '\r'])
            .split(['\n', '\r'])
            .next()
            .is_some_and(|line| line.encode_utf16().count() > self.limit)
    }
}

/// Where the first leaf of the line that starts at `line_start` begins: at the whitespace that broke the line, or at the
/// line break itself inside a raw string.
fn line_start(layout: &Layout<'_>, line_start: usize) -> usize {
    let mut start = line_start;
    loop {
        let Some(line_break) = start.checked_sub(1) else {
            return 0;
        };
        match layout.piece_around(line_break) {
            Some(piece) if piece.kind == OpaqueKind::Comment => {
                start = layout
                    .text
                    .get(..piece.range.start)
                    .and_then(|before| before.rfind('\n'))
                    .map_or(0, |index| index + 1);
            }
            Some(_) => return line_break,
            None => return run_before(layout.text, start).start,
        }
    }
}

/// Whether the line whose last code ends at `end` may be as long as it likes.
fn is_exempt(file: &SourceFile, layout: &Layout<'_>, line_start: usize, end: usize) -> bool {
    let text = layout.text;
    let line = text.get(line_start..end).unwrap_or_default().trim_start();
    if line.starts_with("package ") || line.starts_with("import ") {
        return true;
    }
    let last = end.saturating_sub(1);
    let Some(piece) = layout.piece_around(last) else {
        let is_comma = text.get(last..end) == Some(",");
        return is_comma && is_lone_string(file, layout, last);
    };
    let piece_text = text.get(piece.range.clone()).unwrap_or_default();
    match piece.kind {
        OpaqueKind::RawText => true,
        OpaqueKind::Comment => is_kdoc(piece_text) || is_first_on_line(text, piece.range.start),
        OpaqueKind::Text => is_lone_string(file, layout, end),
        OpaqueKind::Name => false,
    }
}

fn is_first_on_line(text: &str, start: usize) -> bool {
    let before = run_before(text, start);
    before.start == 0 || text.get(before).is_some_and(|run| run.contains('\n'))
}

/// Whether a string literal ends at `end` and is the first thing on the line where it starts.
fn is_lone_string(file: &SourceFile, layout: &Layout<'_>, end: usize) -> bool {
    file.root()
        .descendant_for_byte_range(end.saturating_sub(1), end)
        .and_then(|quote| quote.parent())
        .filter(|parent| parent.kind().ends_with("string_literal") && parent.end_byte() == end)
        .is_some_and(|string| is_first_on_line(layout.text, string.start_byte()))
}

struct NoTrailingSpaces;

impl Rule for NoTrailingSpaces {
    fn id(&self) -> &'static str {
        "no-trailing-spaces"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        for line in lines(&file.text) {
            let body = file.text.get(line.clone()).unwrap_or_default();
            let kept = line.start + body.trim_end().len();
            if body.ends_with(' ') && !file.is_in_raw_string(kept) {
                report.report_at(kept, "Trailing space(s)");
            }
        }
    }
}

struct NoConsecutiveBlankLines;

impl Rule for NoConsecutiveBlankLines {
    fn id(&self) -> &'static str {
        "no-consecutive-blank-lines"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let text = file.text.as_str();
        let constructors = constructor_starts(file);
        for run in Layout::new(file).whitespace().filter(|run| run.start > 0) {
            let gap = text.get(run.clone()).unwrap_or_default();
            let Some(second) = second_line_break(gap, run.start) else {
                continue;
            };
            let is_before_constructor = constructors.contains(&run.end);
            if is_before_constructor {
                report.report_at(second, "Needless blank line(s)");
            } else if newlines(gap) > 2 || run.end == text.len() {
                report.report_at(advance(text, second, 1), "Needless blank line(s)");
            }
        }
    }
}

/// Where the primary constructors start that come right after the name of their class.
fn constructor_starts(file: &SourceFile) -> Vec<usize> {
    let mut starts = Vec::new();
    super::walk::each_node(file.root(), &mut |node| {
        if node.kind() == "primary_constructor"
            && node
                .prev_sibling()
                .is_some_and(|previous| previous.kind() == "identifier")
        {
            starts.push(node.start_byte());
        }
    });
    starts
}

struct FinalNewline;

impl Rule for FinalNewline {
    fn id(&self) -> &'static str {
        "final-newline"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let text = file.text.as_str();
        let ending = run_before(text, text.len());
        let has_newline = text.get(ending).is_some_and(|run| run.contains('\n'));
        if let Some((last, _)) = text.char_indices().next_back().filter(|_| !has_newline) {
            report.report_at(last, "File must end with a newline (\\n)");
        }
    }
}
