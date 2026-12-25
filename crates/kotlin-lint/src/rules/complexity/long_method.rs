//! `LongMethod`: a function whose body holds too many lines of code.

use std::collections::HashMap;

use super::util::{
    all_of_kind, enclosing_function, function_body, lines_of_code, name_node, plain,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_THRESHOLD: usize = 60;

/// Reports functions with at least `threshold` lines of code.
pub(super) struct LongMethod {
    threshold: usize,
}

impl LongMethod {
    pub(super) fn new(config: &Config) -> Self {
        let threshold = config
            .detekt
            .rule("LongMethod")
            .map_or(DEFAULT_THRESHOLD, |rule| {
                rule.usize("threshold", DEFAULT_THRESHOLD)
            });
        Self { threshold }
    }
}

impl Rule for LongMethod {
    fn id(&self) -> &'static str {
        "LongMethod"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let functions = all_of_kind(file.root(), "function_declaration");
        let own: Vec<usize> = functions
            .iter()
            .map(|function| function_body(*function).map_or(0, |body| lines_of_code(file, body)))
            .collect();
        // detekt takes the whole of each function nested right inside an outermost one off its count.
        let mut nested: HashMap<usize, usize> = HashMap::new();
        for function in &functions {
            if let Some(parent) = enclosing_function(*function) {
                *nested.entry(parent.id()).or_default() += lines_of_code(file, *function);
            }
        }
        for (function, lines) in functions.iter().zip(&own) {
            let is_outermost = enclosing_function(*function).is_none();
            let counted = match nested.get(&function.id()) {
                Some(inner) if is_outermost => lines.saturating_sub(*inner),
                _ => *lines,
            };
            let Some(name) = name_node(*function) else {
                continue;
            };
            if counted >= self.threshold {
                report.report_at(
                    name.start_byte(),
                    format!(
                        "The function {} is too long ({counted}). The maximum length is {}.",
                        plain(file.text_of(name)),
                        self.threshold
                    ),
                );
            }
        }
    }
}
