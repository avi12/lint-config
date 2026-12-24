//! ktlint rules about modifiers, operators, round brackets, semicolons and the length of lines.

mod line_length;
mod modifiers;
mod operators;
mod parentheses;
mod semicolons;

use super::tree_rule::{Check, boxed};
use crate::config::Config;
use crate::rules::Rule;

/// Every rule of the family by name.
const RULES: [(&str, Check); 7] = [
    ("max-line-length", line_length::check),
    ("modifier-list-spacing", modifiers::check),
    ("no-semi", semicolons::check),
    ("op-spacing", operators::operator_spacing),
    ("paren-spacing", parentheses::check),
    ("unary-op-spacing", operators::unary_operator_spacing),
    (
        "unnecessary-parentheses-before-trailing-lambda",
        parentheses::empty_before_lambda,
    ),
];

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    boxed(&RULES)
}
