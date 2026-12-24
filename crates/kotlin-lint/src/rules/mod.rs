//! The rules, one module per concern, and the list the engine runs.

mod approx;
mod complexity;
mod detekt_bugs;
mod detekt_idioms;
mod detekt_rest;
mod format;
mod ktlint;
mod naming;
mod psi;
mod style;
mod suppressions;

pub(crate) use suppressions::{Suppressions, suppressions_of};

use crate::config::Config;
use crate::finding::{Finding, Tool};
use crate::source::SourceFile;
use format::layout::advance_within;
pub(crate) use psi::is_script;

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

    /// The path of the file the report is about.
    #[must_use]
    pub fn path(&self) -> &'a str {
        &self.file.path
    }

    /// Reports `message` at the byte `offset`, unless a `@Suppress` there hides the rule from ktlint.
    pub fn report_at(&mut self, offset: usize, message: impl Into<String>) {
        self.report_past(offset, 0, message);
    }

    /// Reports `message` so many UTF-16 `units` after the byte `offset`, line ends counting as one: a place no byte
    /// stands for when it lies inside a character of two units.
    pub fn report_past(&mut self, offset: usize, units: usize, message: impl Into<String>) {
        let tool = self.rule.tool();
        let is_suppressed = match tool {
            Tool::Ktlint => self.file.is_suppressed(self.rule.id(), offset),
            Tool::Detekt => self.file.is_detekt_suppressed(
                self.rule.id(),
                self.config.detekt.rule_set(self.rule.id()),
                offset,
            ),
        };
        if is_suppressed {
            return;
        }
        let (byte, rest) = advance_within(&self.file.text, offset, units);
        let (line, column) = self.file.position_of(byte);
        self.found.push(Finding {
            path: self.file.path.clone(),
            line,
            column: column + rest,
            tool,
            rule: self.rule.id(),
            message: message.into(),
        });
    }
}

/// Every rule the linter knows, each family built from `config`.
#[must_use]
pub fn all(config: &Config) -> Vec<Box<dyn Rule>> {
    [
        format::rules(config),
        ktlint::rules(config),
        naming::rules(config),
        complexity::rules(config),
        style::rules(config),
        approx::rules(config),
        detekt_rest::rules(config),
        detekt_bugs::rules(config),
        detekt_idioms::rules(config),
    ]
    .into_iter()
    .flatten()
    .collect()
}
