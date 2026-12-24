//! The rules, one module per concern, and the list the engine runs.

pub mod imports;
pub mod text;

use crate::finding::{Finding, Tool};
use crate::source::SourceFile;

/// A check that reads one file and reports where it fails.
pub trait Rule: Sync {
    /// The name the replaced tool gives the rule.
    fn id(&self) -> &'static str;
    /// The tool the rule replaces.
    fn tool(&self) -> Tool;
    /// Looks at `file` and pushes what it finds to `report`.
    fn check(&self, file: &SourceFile, report: &mut Report<'_>);
}

/// Where a rule writes its findings; it fills in the file, tool and rule name.
pub struct Report<'a> {
    file: &'a SourceFile,
    rule: &'a dyn Rule,
    found: &'a mut Vec<Finding>,
}

impl<'a> Report<'a> {
    /// A report of `rule` over `file`, writing to `found`.
    pub fn new(file: &'a SourceFile, rule: &'a dyn Rule, found: &'a mut Vec<Finding>) -> Self {
        Self { file, rule, found }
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

/// Every rule the linter knows.
#[must_use]
pub fn all() -> Vec<&'static dyn Rule> {
    let mut rules: Vec<&'static dyn Rule> = Vec::new();
    rules.extend(text::RULES);
    rules.extend(imports::RULES);
    rules
}
