//! `no-semi` and `no-multi-spaces`.

use std::ops::Range;

use super::walk::each_node;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(NoSemi), Box::new(NoMultiSpaces)]
}

struct NoSemi;

impl Rule for NoSemi {
    fn id(&self) -> &'static str {
        "no-semi"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let mut line_start = 0;
        for line in file.text.split_inclusive('\n') {
            let body = line.trim_end_matches(['\n', '\r']).trim_end();
            let offset = line_start + body.len().saturating_sub(1);
            line_start += line.len();
            if body.ends_with(';') && is_removable(file, offset) {
                report.report_at(offset, "Unnecessary semicolon");
            }
        }
    }
}

/// Whether the `;` at `offset` is code (not text) that no enum body or `for` header needs.
fn is_removable(file: &SourceFile, offset: usize) -> bool {
    if file.is_in_comment(offset) || file.is_in_raw_string(offset) {
        return false;
    }
    let Some(mut node) = file.root().descendant_for_byte_range(offset, offset + 1) else {
        return false;
    };
    loop {
        let kind = node.kind();
        let is_text = kind.contains("string") || kind.contains("comment");
        if is_text || matches!(kind, "enum_class_body" | "for_statement") {
            return false;
        }
        match node.parent() {
            Some(parent)
                if parent.start_byte() <= offset && !matches!(kind, "block" | "class_body") =>
            {
                node = parent;
            }
            _ => return true,
        }
    }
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
        let mut strings: Vec<Range<usize>> = Vec::new();
        each_node(file.root(), &mut |node| {
            if matches!(node.kind(), "string_literal" | "multiline_string_literal") {
                strings.push(node.byte_range());
            }
        });
        let mut start = 0;
        for line in file.text.split_inclusive('\n') {
            report_runs(file, &strings, start, line, report);
            start += line.len();
        }
    }
}

/// Reports each run of two or more spaces inside `line` (which starts at byte `start`).
fn report_runs(
    file: &SourceFile,
    strings: &[Range<usize>],
    start: usize,
    line: &str,
    report: &mut Report<'_>,
) {
    let body = line.trim_end_matches(['\n', '\r']);
    let mut run_start: Option<usize> = None;
    for (index, symbol) in body.char_indices().chain([(body.len(), '\0')]) {
        if symbol == ' ' {
            run_start.get_or_insert(index);
            continue;
        }
        let Some(from) = run_start.take() else {
            continue;
        };
        let offset = start + from;
        let is_long = index - from >= 2 && from > 0 && symbol != '\0';
        let is_inside =
            file.is_in_comment(offset) || strings.iter().any(|range| range.contains(&offset));
        if is_long && !is_inside {
            report.report_at(offset + 1, "Unnecessary long whitespace");
        }
    }
}
