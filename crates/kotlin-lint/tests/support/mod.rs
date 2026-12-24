//! Shared helpers for rule tests: lint a snippet under a config and read the findings back.

use kotlin_lint::config::{Config, DetektConfig};
use kotlin_lint::finding::{Finding, Tool};
use kotlin_lint::rules::{self, Report};
use kotlin_lint::source::SourceFile;

/// Findings of every enabled rule on `text` (as file `A.kt`) under the default config.
pub(crate) fn lint_text(text: &str) -> Vec<Finding> {
    lint_with(text, &Config::default())
}

/// Findings on `text` as file `path` under `config` (a disabled or excluded rule does not run).
pub(crate) fn lint_at(path: &str, text: &str, config: &Config) -> Vec<Finding> {
    let file = SourceFile::parse(path.to_owned(), text.to_owned()).expect("parses");
    let mut found = Vec::new();
    for rule in rules::all(config) {
        if config.is_rule_enabled(rule.as_ref(), path) {
            rule.check(
                &file,
                &mut Report::new(&file, rule.as_ref(), config, &mut found),
            );
        }
    }
    found
}

/// Findings on `text` as `A.kt` under `config`.
pub(crate) fn lint_with(text: &str, config: &Config) -> Vec<Finding> {
    lint_at("A.kt", text, config)
}

/// A default config with `yml` read as the detekt file.
pub(crate) fn config_with_detekt(yml: &str) -> Config {
    Config {
        detekt: DetektConfig::parse(yml),
        ..Config::default()
    }
}

/// The names of the rules that fired on `text`.
pub(crate) fn rule_names(text: &str) -> Vec<&'static str> {
    lint_text(text).iter().map(|finding| finding.rule).collect()
}

/// The findings of the ktlint rules on `text`, for a test that is not about detekt's twin of a rule.
pub(crate) fn lint_ktlint(text: &str) -> Vec<Finding> {
    let mut found = lint_text(text);
    found.retain(|finding| finding.tool == Tool::Ktlint);
    found
}
