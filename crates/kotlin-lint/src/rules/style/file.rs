//! The file-level rules: `WildcardImport` and `NewLineAtEndOfFile`.

use super::shared::each_node;
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The imports detekt lets be wildcards when the config says nothing.
const DEFAULT_EXCLUDED: [&str; 1] = ["java.util.*"];

struct WildcardImport {
    excluded: Vec<String>,
}

impl Rule for WildcardImport {
    fn id(&self) -> &'static str {
        "WildcardImport"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            if node.kind() != "import" {
                return;
            }
            let path = file.text_of(node).trim_start_matches("import").trim();
            let is_wildcard = path.ends_with(".*") && !path.contains(" as ");
            let is_excluded = self.excluded.iter().any(|allowed| allowed == path);
            if is_wildcard && !is_excluded {
                report.report_at(
                    node.start_byte(),
                    format!(
                        "{path} is a wildcard import. Replace it with fully qualified imports."
                    ),
                );
            }
        });
    }
}

struct NewLineAtEndOfFile;

impl Rule for NewLineAtEndOfFile {
    fn id(&self) -> &'static str {
        "NewLineAtEndOfFile"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if !file.text.is_empty() && !file.text.ends_with('\n') {
            report.report_at(
                file.text.len(),
                format!("The file {} is not ending with a new line.", file.path),
            );
        }
    }
}

/// The rules of this module.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let found = config.detekt.rule("WildcardImport");
    let listed = found
        .as_ref()
        .map_or_else(Vec::new, |settings| settings.strings("excludeImports"));
    let excluded = if listed.is_empty() {
        DEFAULT_EXCLUDED
            .iter()
            .map(|path| (*path).to_owned())
            .collect()
    } else {
        listed.into_iter().map(str::to_owned).collect()
    };
    vec![
        Box::new(WildcardImport { excluded }),
        Box::new(NewLineAtEndOfFile),
    ]
}
