//! ktlint's `indent`: where each line starts, for the `ktlint_official` code style indented with spaces.
//!
//! A port of ktlint 1.8.0's `IndentationRule`. It walks the [`psi`] tree with a stack of [`contexts`]: each construct
//! that is entered says how the lines inside it are indented, and each line break is held against the innermost one.

mod closing_quotes;
mod contexts;
mod psi;
mod table;
mod walk;

use std::path::Path;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Places in the file, by bytes, and what is wrong there.
type Findings = Vec<(usize, String)>;

/// ktlint's own default for `indent_size`.
const DEFAULT_INDENT: usize = 4;

/// The rules of this family under `config`; none when the indent is not made of spaces.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let properties = &config.editorconfig;
    let is_off = properties.get("indent_style") == Some("tab")
        || matches!(properties.get("indent_size"), Some("unset" | "tab"));
    if is_off {
        return Vec::new();
    }
    vec![Box::new(Indent {
        settings: Settings {
            size: properties.usize("indent_size", DEFAULT_INDENT),
            has_indented_arrows: properties.get("ij_kotlin_indent_before_arrow_on_new_line")
                == Some("true"),
        },
    })]
}

/// What the config says.
#[derive(Clone, Copy)]
struct Settings {
    /// The spaces of one indent.
    size: usize,
    /// Whether the arrow of a `when` branch is indented when it starts a line.
    has_indented_arrows: bool,
}

struct Indent {
    settings: Settings,
}

impl Rule for Indent {
    fn id(&self) -> &'static str {
        "indent"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let is_script = Path::new(&file.path)
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("kts"));
        let Some(tree) = psi::parse(&file.text, is_script) else {
            return;
        };
        for (offset, message) in walk::findings(&tree, self.settings) {
            report.report_at(offset, message);
        }
    }
}
