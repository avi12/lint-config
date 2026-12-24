//! The checks, one module per concern, and the table of the rules they answer for.

mod class_signature;
mod comments;
mod context;
mod declarations;
mod element_wrapping;
mod function_signature;
mod list_wrapping;

use super::Check;
use super::model::{Model, Part};

/// Every rule of the family by its ktlint name.
pub(super) const ALL: [(&str, Check); 15] = [
    ("function-signature", function_signature::check),
    ("class-signature", class_signature::check),
    ("parameter-list-wrapping", list_wrapping::check),
    ("parameter-wrapping", element_wrapping::check_parameters),
    ("property-wrapping", element_wrapping::check_properties),
    ("function-expression-body", declarations::check_block_bodies),
    ("modifier-order", declarations::check_modifier_order),
    ("no-unit-return", declarations::check_unit_returns),
    ("no-empty-class-body", declarations::check_empty_bodies),
    ("type-argument-comment", comments::check_type_arguments),
    ("type-parameter-comment", comments::check_type_parameters),
    ("value-argument-comment", comments::check_value_arguments),
    ("value-parameter-comment", comments::check_value_parameters),
    ("context-receiver-wrapping", context::check_receivers),
    ("context-receiver-list-wrapping", context::check_parameters),
];

/// The first entry of the modifier list before `keyword` that is no annotation, a comment between two entries
/// included; `None` when there is no such entry.
fn first_modifier(model: &Model, keyword: usize) -> Option<(usize, Option<Part>)> {
    let modifiers = model.modifiers_before(keyword)?;
    let mut after = modifiers.start;
    for entry in &modifiers.entries {
        let comment = (after..entry.start).find(|&index| model.leaves.is_comment(index));
        if let Some(comment) = comment {
            return Some((comment, None));
        }
        let is_annotation = matches!(entry.part, Part::Annotation | Part::AnnotationGroup);
        if !is_annotation {
            return Some((entry.start, Some(entry.part)));
        }
        after = entry.end;
    }
    None
}
