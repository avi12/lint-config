//! `ForbiddenComment`: comments that carry a marker the config forbids.

use super::shared::each_node;
use crate::config::Config;
use crate::finding::Tool;
use crate::pattern::Pattern;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// A marker the config forbids and what to tell about it.
struct Forbidden {
    value: String,
    message: String,
}

pub(super) struct ForbiddenComment {
    forbidden: Vec<Forbidden>,
    allowed: Option<Pattern>,
}

/// The markers detekt forbids when the config lists none.
const DEFAULT_VALUES: [&str; 3] = ["FIXME:", "STOPSHIP:", "TODO:"];

impl ForbiddenComment {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("ForbiddenComment");
        let listed: Vec<Forbidden> = rule
            .as_ref()
            .map_or_default(|found| found.maps("comments"))
            .iter()
            .filter_map(|entry| {
                let value = entry.get("value")?.as_str()?.to_owned();
                let message = entry
                    .get("reason")
                    .and_then(|reason| reason.as_str())
                    .map_or_else(|| default_message(&value), str::to_owned);
                Some(Forbidden { value, message })
            })
            .collect();
        let forbidden = if listed.is_empty() {
            DEFAULT_VALUES
                .iter()
                .map(|value| Forbidden {
                    value: (*value).to_owned(),
                    message: default_message(value),
                })
                .collect()
        } else {
            listed
        };
        let allowed = rule
            .as_ref()
            .map(|found| found.string("allowedPatterns", ""))
            .filter(|source| !source.is_empty())
            .map(Pattern::new);
        Self { forbidden, allowed }
    }
}

fn default_message(value: &str) -> String {
    format!("This comment contains '{value}' that has been forbidden.")
}

/// Where a `/** */` comment's text starts and what it holds before its first tag.
fn kdoc_content(comment: &str) -> (usize, String) {
    let body = comment.strip_prefix("/**").unwrap_or(comment);
    let body = body.strip_suffix("*/").unwrap_or(body);
    let leading = body.len() - body.trim_start().len();
    let is_line_break_first = body.get(..leading).is_some_and(|gap| gap.contains('\n'));
    let start = if is_line_break_first { 3 + leading } else { 3 };
    let mut content = String::new();
    for line in body.lines() {
        let words = line.trim_start().trim_start_matches('*').trim_start();
        if words.starts_with('@') {
            break;
        }
        content.push_str(line);
        content.push('\n');
    }
    (start, content)
}

impl Rule for ForbiddenComment {
    fn id(&self) -> &'static str {
        "ForbiddenComment"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            if !node.kind().ends_with("comment") {
                return;
            }
            let text = file.text_of(node);
            let is_kdoc = text.starts_with("/**") && text != "/**/";
            let (shift, content) = if is_kdoc {
                kdoc_content(text)
            } else {
                (0, text.to_owned())
            };
            if self
                .allowed
                .as_ref()
                .is_some_and(|pattern| pattern.matches_in(&content))
            {
                return;
            }
            for forbidden in &self.forbidden {
                if content.contains(&forbidden.value) {
                    report.report_at(node.start_byte() + shift, forbidden.message.clone());
                }
            }
        });
    }
}
