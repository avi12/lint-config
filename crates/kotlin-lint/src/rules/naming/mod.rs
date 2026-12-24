//! The naming family: ktlint's `filename`, `class-naming`, `property-naming`, `function-naming` and
//! `package-name`, and detekt's naming rules that need no type information.

mod class;
mod filename;
mod function;
mod ktlint;
mod options;
mod package;
mod pattern;
mod property;
mod walk;


use super::{Report, Rule};
use crate::config::Config;
use crate::finding::Tool;
use crate::source::SourceFile;
use options::Options;

/// What a named rule runs on a file, with the options its detekt section holds.
type Check = fn(&SourceFile, &mut Report<'_>, &Options<'_>);

/// A rule made of a name, the tool it replaces and a check function.
struct Named {
    id: &'static str,
    tool: Tool,
    is_default_active: bool,
    /// Folders detekt's own config leaves a rule out of (used when the config sets no `excludes`).
    default_excluded_folders: &'static [&'static str],
    check: Check,
}

/// The folders of test sources, where detekt's default config skips `FunctionNaming`.
const TEST_FOLDERS: &[&str] = &[
    "test",
    "androidTest",
    "commonTest",
    "jvmTest",
    "androidUnitTest",
    "androidInstrumentedTest",
    "jsTest",
    "iosTest",
];

/// Whether a folder named like one of `folders` lies on `path`.
fn is_in_folder(path: &str, folders: &[&str]) -> bool {
    let mut parts = path.split(['/', '\\']).collect::<Vec<_>>();
    parts.pop();
    parts.iter().any(|part| folders.contains(part))
}

impl Named {
    fn ktlint(id: &'static str, check: Check) -> Box<dyn Rule> {
        Box::new(Self {
            id,
            tool: Tool::Ktlint,
            is_default_active: true,
            default_excluded_folders: &[],
            check,
        })
    }

    /// A detekt rule that, unless the config sets `excludes`, leaves out the folders named `folders`.
    fn detekt_skipping(
        id: &'static str,
        folders: &'static [&'static str],
        check: Check,
    ) -> Box<dyn Rule> {
        Box::new(Self {
            id,
            tool: Tool::Detekt,
            is_default_active: true,
            default_excluded_folders: folders,
            check,
        })
    }

    fn detekt(id: &'static str, is_default_active: bool, check: Check) -> Box<dyn Rule> {
        Box::new(Self {
            id,
            tool: Tool::Detekt,
            is_default_active,
            default_excluded_folders: &[],
            check,
        })
    }
}

impl Rule for Named {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        self.tool
    }

    fn is_detekt_default_active(&self) -> bool {
        self.is_default_active
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let options = Options::new(report.config(), self.tool, self.id);
        let is_skipped = !self.default_excluded_folders.is_empty()
            && !options.has("excludes")
            && is_in_folder(&file.path, self.default_excluded_folders);
        if !is_skipped {
            (self.check)(file, report, &options);
        }
    }
}

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    [
        filename::rules(),
        ktlint::rules(),
        class::rules(),
        function::rules(),
        property::rules(),
        package::rules(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
