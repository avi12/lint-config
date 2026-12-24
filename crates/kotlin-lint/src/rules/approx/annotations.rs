//! `ForbiddenAnnotation`: an annotation the config bans by its full name.

use tree_sitter::Node;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::approx::scan::walk;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The packages Kotlin imports into every file.
const DEFAULT_IMPORTS: [&str; 4] = ["kotlin", "kotlin.annotation", "kotlin.jvm", "java.lang"];

struct Banned {
    package: String,
    simple: String,
    reason: Option<String>,
}

/// Resolves an annotation's name through the file's imports, which is all its type needs.
pub(super) struct ForbiddenAnnotation {
    banned: Vec<Banned>,
}

impl ForbiddenAnnotation {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("ForbiddenAnnotation");
        let banned = rule.as_ref().map_or_else(Vec::new, |found| {
            found
                .maps("annotations")
                .iter()
                .filter_map(|entry| {
                    let value = entry
                        .get("value")
                        .and_then(|value| value.as_str())
                        .or_else(|| entry.as_str())?;
                    let (package, simple) = value.rsplit_once('.')?;
                    let reason = entry
                        .get("reason")
                        .and_then(|reason| reason.as_str())
                        .map(str::to_owned);
                    Some(Banned {
                        package: package.to_owned(),
                        simple: simple.to_owned(),
                        reason,
                    })
                })
                .collect()
        });
        Self { banned }
    }
}

/// The name written after `@` (and after a use-site target such as `file:`), without arguments.
fn written_name<'file>(file: &'file SourceFile, annotation: Node<'_>) -> &'file str {
    let text = file.text_of(annotation).trim_start_matches('@');
    let head = text.split(['(', '<', '\n', ' ']).next().unwrap_or_default();
    head.rsplit(':').next().unwrap_or(head)
}

/// Whether `written` stands for `banned` in a file with these `imports`.
fn is_banned(imports: &[&str], written: &str, banned: &Banned) -> bool {
    let full = format!("{}.{}", banned.package, banned.simple);
    if written == full {
        return true;
    }
    let is_imported = imports.iter().any(|import| {
        import.split_once(" as ").map_or_else(
            || *import == full && written == banned.simple,
            |(path, alias)| path.trim() == full && written == alias.trim(),
        )
    });
    let is_default = written == banned.simple
        && DEFAULT_IMPORTS.contains(&banned.package.as_str())
        && !imports
            .iter()
            .any(|import| import.rsplit('.').next() == Some(written));
    is_imported || is_default
}

impl Rule for ForbiddenAnnotation {
    fn id(&self) -> &'static str {
        "ForbiddenAnnotation"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let imports: Vec<&str> = file
            .text
            .lines()
            .filter_map(|line| line.strip_prefix("import "))
            .map(str::trim)
            .collect();
        walk(file.root(), &mut |node| {
            if !matches!(node.kind(), "annotation" | "file_annotation") {
                return;
            }
            let written = written_name(file, node);
            let Some(banned) = self
                .banned
                .iter()
                .find(|banned| is_banned(&imports, written, banned))
            else {
                return;
            };
            let because = banned
                .reason
                .as_ref()
                .map_or_else(String::new, |reason| format!(": {reason}"));
            report.report_at(
                node.start_byte(),
                format!(
                    "The annotation `{}.{}` has been forbidden{because}",
                    banned.package, banned.simple
                ),
            );
        });
    }
}
