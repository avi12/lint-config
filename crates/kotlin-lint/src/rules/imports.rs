//! Rules that read the import list.

use super::{Report, Rule};
use crate::config::Config;
use crate::finding::Tool;
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    vec![Box::new(NoWildcardImports)]
}

struct NoWildcardImports;

impl Rule for NoWildcardImports {
    fn id(&self) -> &'static str {
        "no-wildcard-imports"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let root = file.root();
        let mut cursor = root.walk();
        for child in root.children(&mut cursor) {
            let is_wildcard =
                child.kind() == "import" && file.text_of(child).trim_end().ends_with(".*");
            if is_wildcard {
                report.report_at(child.start_byte(), "Wildcard import");
            }
        }
    }
}
