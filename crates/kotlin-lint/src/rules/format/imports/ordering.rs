//! `import-ordering`, for the layout `*,java.**,javax.**,kotlin.**,^` that ktlint starts from.

use std::collections::HashSet;
use std::ops::Range;

use super::{Import, imports_of};
use crate::finding::Tool;
use crate::rules::format::layout::{is_blank, newlines, run_after};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const MESSAGE: &str = "Imports must be ordered in lexicographic order without any empty lines in-between with \"java\", \"javax\", \"kotlin\" and aliases in the end";
const COMMENT_NOTE: &str = " -- no autocorrection due to comments in the import list";

/// The packages with a group of their own after all other imports, in order.
const LATE_PACKAGES: [&str; 3] = ["java", "javax", "kotlin"];

pub(super) struct ImportOrdering;

impl Rule for ImportOrdering {
    fn id(&self) -> &'static str {
        "import-ordering"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let imports = imports_of(file);
        let Some(first) = imports.first() else {
            return;
        };
        let mut seen = HashSet::new();
        let unique: Vec<&Import<'_>> = imports
            .iter()
            .filter(|import| {
                let is_new = seen.insert(import.text);
                if !is_new {
                    report.report_at(import.start, format!("Duplicate '{}' found", import.text));
                }
                is_new
            })
            .collect();
        let gaps = gaps_of(file, &imports);
        if gaps.iter().any(|gap| gap.has_comment) {
            report.report_at(first.start, format!("{MESSAGE}{COMMENT_NOTE}"));
            return;
        }
        let is_unordered = !unique.is_sorted_by_key(|import| sort_key(import));
        if is_unordered || gaps.iter().any(|gap| gap.is_loose) {
            report.report_at(first.start, MESSAGE);
        }
    }
}

/// The group of an import, then its path with its alias.
fn sort_key(import: &Import<'_>) -> (usize, String) {
    let path = import.path.as_str();
    if let Some(alias) = &import.alias {
        return (LATE_PACKAGES.len() + 1, format!("{path} as {alias}"));
    }
    let group = LATE_PACKAGES
        .iter()
        .position(|package| {
            path.strip_prefix(package)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        })
        .map_or(0, |index| index + 1);
    (group, path.to_owned())
}

/// What stands between an import and the next one, or its semicolon.
struct Gap {
    /// A comment that does not belong to the import before it.
    has_comment: bool,
    /// A blank line, or whitespace that breaks no line.
    is_loose: bool,
}

fn gaps_of(file: &SourceFile, imports: &[Import<'_>]) -> Vec<Gap> {
    let text = file.text.as_str();
    let nexts = imports.iter().skip(1).map(|import| Some(import.start));
    imports
        .iter()
        .zip(nexts.chain(std::iter::once(None)))
        .map(|(import, next)| {
            let start = trailing_comments_end(text, import.end);
            let end = next.unwrap_or_else(|| semicolon_end(text, start));
            read_gap(text, start..end)
        })
        .collect()
}

fn read_gap(text: &str, range: Range<usize>) -> Gap {
    let gap = text.get(range).unwrap_or_default();
    let mut runs = gap.split(';').filter(|run| !run.is_empty());
    let is_loose = runs.clone().any(|run| newlines(run) != 1);
    Gap {
        has_comment: !runs.all(is_blank),
        is_loose,
    }
}

/// The byte after the semicolon that ends the last import, or `start` when none does.
fn semicolon_end(text: &str, start: usize) -> usize {
    let end = run_after(text, start).end;
    let rest = text.get(end..).unwrap_or_default();
    if rest.starts_with(';') {
        end + 1
    } else {
        start
    }
}

/// Where the comments that follow an import on its line, and so belong to it, end.
fn trailing_comments_end(text: &str, end: usize) -> usize {
    let mut kept = end;
    loop {
        let run = run_after(text, kept);
        let has_line_break = text.get(run.clone()).is_some_and(|gap| gap.contains('\n'));
        let rest = text.get(run.end..).unwrap_or_default();
        if has_line_break {
            return kept;
        }
        if rest.starts_with("//") {
            return run.end + rest.find(['\r', '\n']).unwrap_or(rest.len());
        }
        let Some(length) = rest
            .strip_prefix("/*")
            .and_then(|body| body.find("*/"))
            .map(|length| length + "/**/".len())
        else {
            return kept;
        };
        kept = run.end + length;
    }
}
