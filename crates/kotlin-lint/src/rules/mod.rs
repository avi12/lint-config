//! The rules, one module per concern, and the list the engine runs.

mod approx;
mod complexity;
mod format;
mod imports;
mod ktlint;
mod naming;
mod style;
mod text;

use crate::config::Config;
use crate::finding::{Finding, Tool};
use crate::source::SourceFile;

/// A check that reads one file and reports where it fails.
pub trait Rule: Send + Sync {
    /// The name the replaced tool gives the rule.
    fn id(&self) -> &'static str;
    /// The tool the rule replaces.
    fn tool(&self) -> Tool;
    /// Whether detekt runs the rule when the config does not list it (ignored for ktlint rules).
    fn is_detekt_default_active(&self) -> bool {
        true
    }
    /// Looks at `file` and pushes what it finds to `report`.
    fn check(&self, file: &SourceFile, report: &mut Report<'_>);
}

/// Where a rule writes its findings; it fills in the file, tool and rule name.
pub struct Report<'a> {
    file: &'a SourceFile,
    rule: &'a dyn Rule,
    config: &'a Config,
    found: &'a mut Vec<Finding>,
}

impl<'a> Report<'a> {
    /// A report of `rule` over `file` under `config`, writing to `found`.
    pub fn new(
        file: &'a SourceFile,
        rule: &'a dyn Rule,
        config: &'a Config,
        found: &'a mut Vec<Finding>,
    ) -> Self {
        Self {
            file,
            rule,
            config,
            found,
        }
    }

    /// The config the run reads (rules may also copy what they need when built).
    #[must_use]
    pub fn config(&self) -> &'a Config {
        self.config
    }

    /// Reports `message` at the byte `offset`.
    pub fn report_at(&mut self, offset: usize, message: impl Into<String>) {
        let before = self.file.text.get(..offset).unwrap_or_default();
        let line = before.matches('\n').count() + 1;
        let line_start = before.rfind('\n').map_or(0, |index| index + 1);
        let column = before.get(line_start..).unwrap_or_default().chars().count() + 1;
        self.found.push(Finding {
            path: self.file.path.clone(),
            line,
            column,
            tool: self.rule.tool(),
            rule: self.rule.id(),
            message: message.into(),
        });
    }
}

/// Every rule the linter knows, each family built from `config`.
#[must_use]
pub fn all(config: &Config) -> Vec<Box<dyn Rule>> {
    [
        text::rules(config),
        imports::rules(config),
        format::rules(config),
        ktlint::rules(config),
        naming::rules(config),
        complexity::rules(config),
        style::rules(config),
        approx::rules(config),
    ]
    .into_iter()
    .flatten()
    .collect()
}
