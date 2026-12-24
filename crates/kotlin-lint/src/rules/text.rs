//! Rules that read lines: length, trailing spaces, blank lines and the final newline.

use super::{Report, Rule};
use crate::config::Config;
use crate::finding::Tool;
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

/// The byte offset where each line starts, with the line's text.
fn lines_with_offsets(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split_inclusive('\n').scan(0, |offset, line| {
        let start = *offset;
        *offset += line.len();
        Some((start, line.trim_end_matches(['\n', '\r'])))
    })
}

/// A line that is one string literal (and maybe a closing `,` or `)`) cannot be wrapped, so ktlint lets it be long.
fn is_lone_string(file: &SourceFile, first_code: usize, line_end: usize) -> bool {
    let Some(literal) = file.string_starting_at(first_code) else {
        return false;
    };
    let rest = file.text.get(literal.end..line_end).unwrap_or_default();
    rest.trim_matches([',', ')', ' ']).is_empty()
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
        for (start, line) in lines_with_offsets(&file.text) {
            let is_declaration = line.starts_with("package ") || line.starts_with("import ");
            let first_code = start + line.len() - line.trim_start().len();
            if is_declaration || file.is_in_raw_string(start) || file.is_in_comment(first_code) {
                continue;
            }
            if line.encode_utf16().count() > self.limit {
                let offset = line
                    .char_indices()
                    .nth(self.limit - 1)
                    .map_or(start, |(index, _)| start + index);
                if file.is_in_raw_string(offset)
                    || is_lone_string(file, first_code, start + line.len())
                {
                    continue;
                }
                report.report_at(offset, format!("Exceeded max line length ({})", self.limit));
            }
        }
    }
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
        for (start, line) in lines_with_offsets(&file.text) {
            let kept = line.trim_end_matches([' ', '\t']).len();
            if kept < line.len() && !file.is_in_raw_string(start + kept) {
                report.report_at(start + kept, "Trailing space(s)");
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
        let mut previous_was_blank = false;
        for (start, line) in lines_with_offsets(&file.text) {
            let is_blank = line.trim().is_empty() && !file.is_in_raw_string(start);
            if is_blank && previous_was_blank {
                report.report_at(start, "Needless blank line(s)");
            }
            previous_was_blank = is_blank;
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
        let is_missing = !file.text.is_empty() && !file.text.ends_with('\n');
        if is_missing {
            report.report_at(file.text.len(), "File must end with a newline (\\n)");
        }
    }
}
