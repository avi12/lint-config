//! Rules that read lines: trailing spaces and the final newline.

use std::ops::Range;

use super::layout::run_before;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(NoTrailingSpaces), Box::new(FinalNewline)]
}

/// The byte range of each line, without its line end.
fn lines(text: &str) -> impl Iterator<Item = Range<usize>> {
    text.split_inclusive('\n').scan(0, |offset, line| {
        let start = *offset;
        *offset += line.len();
        Some(start..start + line.trim_end_matches(['\n', '\r']).len())
    })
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
