//! `spacing-around-angle-brackets`, `type-argument-list-spacing` and `type-parameter-list-spacing`.

use super::Sink;
use super::syntax::{Outline, Role, TypeParameterOwner};

const NOT_HERE: &str = "No whitespace expected at this position";
const NO_SPACE: &str = "No whitespace expected";

/// The opening brackets of `outline` whose role `is_wanted`.
fn opening_brackets(
    outline: &Outline,
    is_wanted: impl Fn(Role) -> bool,
) -> impl Iterator<Item = usize> {
    (1..outline.len()).filter(move |i| outline.symbol(*i) == "<" && is_wanted(outline.role(*i)))
}

/// No spaces before or inside angle brackets.
pub(super) fn angle_bracket_spacing(outline: &Outline, sink: &mut Sink) {
    for open in opening_brackets(outline, Role::is_type_list) {
        let is_after_keyword = matches!(
            outline.keyword(open.saturating_sub(2)),
            "val" | "var" | "fun"
        );
        if outline.is_space(open - 1) && !is_after_keyword {
            sink.add(outline.start(open - 1), "Unexpected spacing before \"<\"");
        }
        report_inside(outline, open + 1, "after \"<\"", sink);
        report_inside(outline, outline.partner(open) - 1, "before \">\"", sink);
    }
}

fn report_inside(outline: &Outline, i: usize, place: &str, sink: &mut Sink) {
    if outline.is_inline_space(i) {
        sink.add(outline.start(i), format!("Unexpected spacing {place}"));
        return;
    }
    let has_more_than_break = outline
        .text(i)
        .rsplit_once('\n')
        .is_some_and(|(before, _)| !matches!(before, "" | "\r"));
    if outline.is_newline(i) && has_more_than_break {
        sink.add(outline.start(i), format!("Single newline expected {place}"));
    }
}

/// No spaces around and inside the type arguments of a call.
pub(super) fn type_argument_spacing(outline: &Outline, sink: &mut Sink) {
    let is_wanted = |role| {
        matches!(
            role,
            Role::TypeArguments | Role::CallTypeArguments | Role::SuperQualifier
        )
    };
    for open in opening_brackets(outline, is_wanted) {
        let close = outline.partner(open);
        let is_qualifier = outline.role(open) == Role::SuperQualifier;
        if outline.is_space(open - 1) && !is_qualifier {
            sink.add(outline.start(open - 1), NOT_HERE);
        }
        if has_space_before_call(outline, open, close) {
            sink.add(outline.start(close + 1), NOT_HERE);
        }
        space_inside(outline, open, ("Expected newline", NOT_HERE), sink);
    }
}

/// Checks the spaces next to both brackets: a list over several lines breaks there, another has none.
fn space_inside(
    outline: &Outline,
    open: usize,
    (wants_break, wants_none): (&'static str, &'static str),
    sink: &mut Sink,
) {
    let close = outline.partner(open);
    let is_multiline = outline.has_newline_between(open, close);
    for i in [open + 1, close - 1] {
        if is_multiline && outline.is_inline_space(i) {
            sink.add(outline.start(i), wants_break);
        }
        if !is_multiline && outline.is_space(i) {
            sink.add(outline.start(i), wants_none);
        }
    }
}

/// Whether a space parts the type arguments from the rest of an expression that ends in no lambda.
fn has_space_before_call(outline: &Outline, open: usize, close: usize) -> bool {
    let next = outline.next_code(close);
    let is_expression = outline.role(open) == Role::CallTypeArguments
        && matches!(outline.symbol(next), "(" | "." | "?." | "::");
    let is_before_lambda =
        outline.symbol(next) == "(" && has_trailing_lambda(outline, outline.partner(next));
    outline.is_space(close + 1) && is_expression && !is_before_lambda
}

fn has_trailing_lambda(outline: &Outline, close: usize) -> bool {
    let next = outline.next_code(close);
    outline.role(next) == Role::Lambda && !outline.has_newline_between(close, next)
}

/// The spaces around and inside type parameters.
pub(super) fn type_parameter_spacing(outline: &Outline, sink: &mut Sink) {
    for open in opening_brackets(outline, |role| matches!(role, Role::TypeParameters(_))) {
        let after = outline.partner(open) + 1;
        match outline.role(open) {
            Role::TypeParameters(TypeParameterOwner::Class) => {
                class_list(outline, open, sink);
            }
            Role::TypeParameters(TypeParameterOwner::TypeAlias) => {
                if outline.is_space(open - 1) {
                    sink.add(outline.start(open - 1), NO_SPACE);
                }
                if outline.is_space(after) {
                    expect_single_space(outline, after, sink);
                }
            }
            Role::TypeParameters(TypeParameterOwner::Function) => {
                let before = open - usize::from(outline.is_space(open - 1));
                expect_single_space(outline, before, sink);
                expect_single_space(outline, after, sink);
            }
            _ => {}
        }
        space_inside(outline, open, ("Expected a newline", NO_SPACE), sink);
    }
}

fn expect_single_space(outline: &Outline, i: usize, sink: &mut Sink) {
    if outline.is_newline(i) {
        sink.add(
            outline.start(i),
            "Expected a single space instead of newline",
        );
    } else if outline.text(i) != " " {
        sink.add(outline.start(i), "Expected a single space");
    }
}

fn class_list(outline: &Outline, open: usize, sink: &mut Sink) {
    let after = outline.partner(open) + 1;
    if outline.is_space(open - 1) {
        sink.add(outline.start(open - 1), NO_SPACE);
    }
    if !outline.is_space(after) {
        return;
    }
    let next = outline.next_code(after);
    let is_inline = !outline.is_newline(after);
    match outline.role(next) {
        Role::Parameters => sink.add(outline.start(after), NO_SPACE),
        Role::ClassBody | Role::EnumBody => expect_single_space(outline, after, sink),
        _ if is_inline && starts_constructor(outline, next) => {
            expect_single_space(outline, after, sink);
        }
        _ => {}
    }
}

/// Whether a primary constructor with the word `constructor` starts at `i`, its modifiers included.
fn starts_constructor(outline: &Outline, i: usize) -> bool {
    let word = outline.modifier_list_at(i).map_or(i, |list| list.next);
    outline.word(word) == "constructor"
        && outline.role(outline.next_code(word)) == Role::KeywordParameters
}
