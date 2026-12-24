//! `InvalidPackageDeclaration`: a `package` that does not match the folders the file is in.

use std::path::{self, Path};

use super::syntax;
use crate::config::Config;
use crate::config::yaml::Yaml;
use crate::finding::Tool;
use crate::rules::psi::{self, Kind};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const RULE: &str = "InvalidPackageDeclaration";

/// Flags a package whose segments are not the last folders of the file's path.
pub(super) struct InvalidPackageDeclaration {
    root_package: String,
    is_root_required: bool,
}

impl InvalidPackageDeclaration {
    /// The rule with the config's `rootPackage` and `requireRootInDeclaration`.
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule(RULE);
        Self {
            root_package: rule
                .as_ref()
                .and_then(|rule| rule.get("rootPackage"))
                .and_then(Yaml::as_str)
                .unwrap_or_default()
                .to_owned(),
            is_root_required: rule.is_some_and(|rule| rule.bool("requireRootInDeclaration", false)),
        }
    }

    fn is_valid(&self, segments: &[&str], file_path: &str) -> bool {
        let declared = segments.join(".");
        let is_outside_root = !declared.starts_with(&self.root_package);
        if self.is_root_required && is_outside_root {
            return false;
        }
        let expected = declared
            .strip_prefix(&self.root_package)
            .unwrap_or(&declared)
            .split('.')
            .filter(|segment| !segment.is_empty());
        // A bare file name says nothing of the folders around it
        let is_bare = Path::new(file_path).parent() == Some(Path::new(""));
        if is_bare {
            return true;
        }
        let Ok(absolute) = path::absolute(Path::new(file_path)) else {
            return true;
        };
        let mut folders = absolute
            .parent()
            .into_iter()
            .flat_map(Path::components)
            .rev()
            .map(path::Component::as_os_str);
        expected
            .rev()
            .all(|segment| folders.next().is_some_and(|folder| folder == segment))
    }
}

impl Rule for InvalidPackageDeclaration {
    fn id(&self) -> &'static str {
        RULE
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        let Some(directive) = tree.all(Kind::PackageDirective).next() else {
            return;
        };
        let Some(keyword) = directive.child(Kind::PackageKeyword) else {
            return;
        };
        let segments: Vec<&str> = std::iter::successors(Some(keyword), |leaf| leaf.next_leaf())
            .take_while(|leaf| leaf.end() <= directive.end())
            .filter(|leaf| leaf.kind() == Kind::Identifier)
            .map(|leaf| syntax::unquoted(leaf.text()))
            .collect();
        if !self.is_valid(&segments, &file.path) {
            report.report_at(
                keyword.start(),
                "The package declaration does not match the actual file location.",
            );
        }
    }
}
