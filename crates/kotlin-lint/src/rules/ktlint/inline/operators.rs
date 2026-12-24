//! `op-spacing`, `unary-op-spacing` and `nullable-type-spacing`.

use super::Sink;
use super::syntax::{Outline, Role};

/// The operators that stand between two spaces.
const SPACED_OPERATORS: [&str; 23] = [
    "&&", "->", "/", "/=", "?:", "=", "==", "===", "!=", "!==", ">", ">=", "<", "<=", "-", "-=",
    "*", "*=", "||", "%", "%=", "+", "+=",
];
/// The operators that touch the operand before or behind them.
const UNARY_OPERATORS: [&str; 6] = ["!", "!!", "+", "-", "++", "--"];
/// The unary operators that may stand behind their operand.
const POSTFIX_OPERATORS: [&str; 3] = ["!!", "++", "--"];
const UNEXPECTED: &str = "Unexpected spacing in unary expression";

/// Spaces on both sides of an operator between two operands.
pub(super) fn operator_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let is_operator = SPACED_OPERATORS.contains(&outline.symbol(i))
            && outline.role(i) != Role::Prefix
            && outline.partner(i) == 0;
        if !is_operator && outline.role(i) != Role::Infix {
            continue;
        }
        let place = match (outline.is_space(i - 1), outline.is_space(i + 1)) {
            (false, false) => "around",
            (false, true) => "before",
            (true, false) => "after",
            (true, true) => continue,
        };
        let offset = if place == "after" {
            outline.end(i)
        } else {
            outline.start(i)
        };
        let symbol = outline.text(i);
        sink.add(offset, format!("Missing spacing {place} \"{symbol}\""));
    }
}

/// No space between a unary operator and its operand.
pub(super) fn unary_operator_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let symbol = outline.symbol(i);
        if !UNARY_OPERATORS.contains(&symbol) {
            continue;
        }
        let is_prefix = outline.role(i) == Role::Prefix;
        if is_prefix && outline.is_space(i + 1) && !outline.is_comment(i + 2) {
            sink.add(outline.start(i + 1), UNEXPECTED);
        }
        let is_apart = outline.is_inline_space(i - 1) && !outline.is_comment(i.saturating_sub(2));
        if !is_prefix && is_apart && POSTFIX_OPERATORS.contains(&symbol) {
            sink.add(outline.start(i - 1), UNEXPECTED);
        }
    }
}

/// No space before the `?` of a type.
pub(super) fn nullable_type_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let is_mark = outline.symbol(i) == "?" || outline.role(i) == Role::NullableDot;
        if is_mark && outline.is_space(i - 1) {
            sink.add(outline.start(i - 1), "Unexpected whitespace");
        }
    }
}
