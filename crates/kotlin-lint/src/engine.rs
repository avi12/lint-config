//! Reads the files in parallel and runs every rule over each parse.

use std::fs;

use rayon::prelude::*;

use crate::finding::Finding;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Lints `paths` with `rules`; findings come back sorted by file, line and column.
#[must_use]
pub fn lint(paths: &[String], rules: &[&dyn Rule]) -> Vec<Finding> {
    let mut found: Vec<Finding> = paths
        .par_iter()
        .flat_map_iter(|path| lint_file(path, rules))
        .collect();
    found.sort_by(|left, right| {
        (&left.path, left.line, left.column).cmp(&(&right.path, right.line, right.column))
    });
    found
}

fn lint_file(path: &str, rules: &[&dyn Rule]) -> Vec<Finding> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let Some(file) = SourceFile::parse(path.to_owned(), text) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for rule in rules {
        rule.check(&file, &mut Report::new(&file, *rule, &mut found));
    }
    found
}
