//! Reads the files in parallel and runs every enabled rule over each parse.

use std::fs;

use rayon::prelude::*;

use crate::config::Config;
use crate::finding::{Finding, Tool};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Which tools' rules a run uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolSelection {
    /// Only ktlint's rules.
    Ktlint,
    /// Only detekt's rules.
    Detekt,
    /// Both.
    All,
}

impl ToolSelection {
    fn includes(self, tool: Tool) -> bool {
        match self {
            Self::All => true,
            Self::Ktlint => tool == Tool::Ktlint,
            Self::Detekt => tool == Tool::Detekt,
        }
    }
}

/// Lints `paths` with `rules` of the selected tools under `config`; findings come back sorted by file, line and
/// column. A rule the config disables (or excludes for a file) does not run on it.
#[must_use]
pub fn lint(
    paths: &[String],
    rules: &[Box<dyn Rule>],
    config: &Config,
    selection: ToolSelection,
) -> Vec<Finding> {
    let chosen: Vec<&dyn Rule> = rules
        .iter()
        .map(Box::as_ref)
        .filter(|rule| selection.includes(rule.tool()))
        .collect();
    let mut found: Vec<Finding> = paths
        .par_iter()
        .flat_map_iter(|path| lint_file(path, &chosen, config))
        .collect();
    found.sort_by(|left, right| {
        (&left.path, left.line, left.column).cmp(&(&right.path, right.line, right.column))
    });
    found
}

fn lint_file(path: &str, rules: &[&dyn Rule], config: &Config) -> Vec<Finding> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Some(file) = SourceFile::parse(path.to_owned(), text) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for &rule in rules {
        if config.is_rule_enabled(rule, path) {
            rule.check(&file, &mut Report::new(&file, rule, config, &mut found));
        }
    }
    found
}
