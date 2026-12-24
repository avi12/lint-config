//! ktlint rules about the layout of declarations' headers.
//!
//! Each follows the rule of the same name in ktlint 1.8.0 with the `ktlint_official` code style, on the leaves of the
//! file instead of ktlint's tree.

mod checks;
mod model;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

use model::Model;

/// `indent_size` when the `.editorconfig` does not say.
const DEFAULT_INDENT: usize = 4;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let layout = Layout {
        max_line_length: config.max_line_length(),
        indent: config.editorconfig.usize("indent_size", DEFAULT_INDENT),
    };
    checks::ALL
        .into_iter()
        .map(|(id, check)| {
            let rule: Box<dyn Rule> = Box::new(HeaderRule { id, check, layout });
            rule
        })
        .collect()
}

/// The numbers of the `.editorconfig` that decide what fits where.
#[derive(Clone, Copy)]
struct Layout {
    /// The longest a line may be.
    max_line_length: usize,
    /// The spaces of one level.
    indent: usize,
}

/// What a rule reads and where it reports.
struct Scope<'a, 'r> {
    file: &'a SourceFile,
    model: &'a Model,
    layout: Layout,
    report: &'a mut Report<'r>,
}

impl Scope<'_, '_> {
    /// Reports `message` where the leaf `index` starts.
    fn flag(&mut self, index: usize, message: impl Into<String>) {
        let offset = self.model.leaves.offset(index);
        self.report.report_at(offset, message);
    }
}

type Check = fn(&mut Scope<'_, '_>);

struct HeaderRule {
    id: &'static str,
    check: Check,
    layout: Layout,
}

impl Rule for HeaderRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let model = Model::read_once(file);
        (self.check)(&mut Scope {
            file,
            model: &model,
            layout: self.layout,
            report,
        });
    }
}
