//! `LateinitUsage`.

use super::shared::{ancestor_of_kind, each_node, has_modifier, is_test_path, name_node};
use crate::config::Config;
use crate::finding::Tool;
use crate::pattern::Pattern;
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

    fn is_excluded(&self, file: &SourceFile, property: tree_sitter::Node<'_>) -> bool {
        let text = file.text_of(property);
        let is_annotated = self.excluded_annotations.iter().any(|name| {
            let simple = name.rsplit('.').next().unwrap_or(name);
            text.contains(&format!("@{simple}"))
        });
        let class_name = ancestor_of_kind(property, &["class_declaration", "object_declaration"])
            .and_then(name_node)
            .map(|node| file.text_of(node));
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
        each_node(file.root(), &mut |node| {
            let is_lateinit =
                node.kind() == "property_declaration" && has_modifier(file, node, "lateinit");
            let is_visited = ancestor_of_kind(node, &["property_declaration"]).is_none();
            if is_lateinit && is_visited && !self.is_excluded(file, node) {
                report.report_at(node.start_byte(), "Usages of lateinit should be avoided.");
            }
        });
    }
}
