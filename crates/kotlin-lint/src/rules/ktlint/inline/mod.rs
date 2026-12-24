//! ktlint rules about spaces inside a line.

mod angles;
mod brackets;
mod control;
mod functions;
mod modifiers;
mod operators;
mod parameters;
mod separators;
mod syntax;
mod templates;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

use syntax::Outline;

/// Where a check puts what it finds, and the one setting some of them read.
struct Sink {
    found: Vec<(usize, String)>,
    max_line_length: usize,
}

impl Sink {
    /// Adds `message` at the byte `offset`.
    fn add(&mut self, offset: usize, message: impl Into<String>) {
        self.found.push((offset, message.into()));
    }

    /// Adds the spaces that should not be before and after the token `i`: one finding, on the token when it has both.
    fn add_unexpected(
        &mut self,
        outline: &Outline,
        i: usize,
        (has_before, has_after): (bool, bool),
    ) {
        let (offset, place) = match (has_before, has_after) {
            (true, true) => (outline.start(i), "around"),
            (true, false) => (outline.start(i - 1), "before"),
            (false, true) => (outline.end(i), "after"),
            (false, false) => return,
        };
        let symbol = outline.text(i);
        self.add(offset, format!("Unexpected spacing {place} \"{symbol}\""));
    }
}

/// Reads a file's outline and adds what it finds.
type Check = fn(&Outline, &mut Sink);

/// Every rule: its ktlint name and its check.
const CHECKS: [(&str, Check); 29] = [
    ("annotation-spacing", modifiers::annotation_spacing),
    ("colon-spacing", separators::colon_spacing),
    ("comma-spacing", separators::comma_spacing),
    ("comment-spacing", templates::comment_spacing),
    ("curly-spacing", brackets::curly_spacing),
    ("dot-spacing", separators::dot_spacing),
    ("double-colon-spacing", separators::double_colon_spacing),
    ("fun-keyword-spacing", functions::keyword_spacing),
    (
        "function-return-type-spacing",
        functions::return_type_spacing,
    ),
    ("function-start-of-body-spacing", functions::body_spacing),
    (
        "function-type-modifier-spacing",
        modifiers::function_type_spacing,
    ),
    (
        "function-type-reference-spacing",
        functions::receiver_spacing,
    ),
    ("keyword-spacing", control::keyword_spacing),
    ("modifier-list-spacing", modifiers::modifier_spacing),
    ("nullable-type-spacing", operators::nullable_type_spacing),
    ("op-spacing", operators::operator_spacing),
    ("parameter-list-spacing", parameters::parameter_list_spacing),
    ("paren-spacing", brackets::parenthesis_spacing),
    ("range-spacing", separators::range_spacing),
    (
        "spacing-around-angle-brackets",
        angles::angle_bracket_spacing,
    ),
    (
        "spacing-between-function-name-and-opening-parenthesis",
        functions::name_spacing,
    ),
    ("square-brackets-spacing", brackets::square_bracket_spacing),
    ("string-template", templates::string_template),
    ("then-spacing", control::then_spacing),
    ("try-catch-finally-spacing", control::try_spacing),
    ("type-argument-list-spacing", angles::type_argument_spacing),
    (
        "type-parameter-list-spacing",
        angles::type_parameter_spacing,
    ),
    ("unary-op-spacing", operators::unary_operator_spacing),
    (
        "unnecessary-parentheses-before-trailing-lambda",
        templates::empty_parentheses,
    ),
];

/// One entry of [`CHECKS`] as a rule.
struct InlineRule {
    id: &'static str,
    check: Check,
    max_line_length: usize,
}

impl Rule for InlineRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let mut sink = Sink {
            found: Vec::new(),
            max_line_length: self.max_line_length,
        };
        syntax::with_outline(&file.text, |outline| (self.check)(outline, &mut sink));
        for (offset, message) in sink.found {
            report.report_at(offset, message);
        }
    }
}

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let max_line_length = config.max_line_length();
    CHECKS
        .into_iter()
        .map(|(id, check)| -> Box<dyn Rule> {
            Box::new(InlineRule {
                id,
                check,
                max_line_length,
            })
        })
        .collect()
}
