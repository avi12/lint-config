//! `LateinitUsage`.

use super::shared::is_test_path;
use crate::config::Config;
use crate::finding::Tool;
use crate::pattern::Pattern;
use crate::rules::psi::{Kind, Psi, tree_of, unquoted};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

pub(super) struct LateinitUsage {
    excluded_annotations: Vec<String>,
    ignored_classes: Option<Pattern>,
}

impl LateinitUsage {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("LateinitUsage");
        let mut excluded_annotations = Vec::new();
        for key in ["excludeAnnotatedProperties", "ignoreAnnotated"] {
            if let Some(found) = &rule {
                excluded_annotations.extend(found.strings(key).into_iter().map(str::to_owned));
            }
        }
        let ignored_classes = rule
            .as_ref()
            .map(|found| found.string("ignoreOnClassesPattern", ""))
            .filter(|source| !source.is_empty())
            .map(Pattern::new);
        Self {
            excluded_annotations,
            ignored_classes,
        }
    }

    fn is_excluded(&self, property: Psi<'_>) -> bool {
        let text = property.text();
        let is_annotated = self.excluded_annotations.iter().any(|name| {
            let simple = name.rsplit('.').next().unwrap_or(name);
            text.contains(&format!("@{simple}"))
        });
        let class_name = property
            .owners()
            .next()
            .and_then(Psi::name)
            .map(|name| unquoted(name.text()));
        let is_class_ignored = self
            .ignored_classes
            .as_ref()
            .zip(class_name)
            .is_some_and(|(pattern, name)| pattern.matches_in(name));
        is_annotated || is_class_ignored
    }
}

impl Rule for LateinitUsage {
    fn id(&self) -> &'static str {
        "LateinitUsage"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if is_test_path(&file.path) {
            return;
        }
        let Some(tree) = tree_of(file) else {
            return;
        };
        for property in tree.all(Kind::Property) {
            // detekt does not look into the value of a property
            let is_visited = !property
                .ancestors()
                .any(|above| above.kind() == Kind::Property);
            if property.has_modifier("lateinit") && is_visited && !self.is_excluded(property) {
                report.report_at(property.start(), "Usages of lateinit should be avoided.");
            }
        }
    }
}
