//! `string-template`, `comment-spacing` and `unnecessary-parentheses-before-trailing-lambda`.

use super::Sink;
use super::syntax::{Kind, Outline, Role};

/// What a comment without a space behind its `//` may start with.
const TIGHT_COMMENTS: [&str; 5] = [
    "// ",
    "//noinspection",
    "//region",
    "//endregion",
    "//language=",
];
/// What a chain of calls is made of, brackets as their opening one.
const CHAIN_SYMBOLS: [&str; 8] = [".", "?.", "!!", "(", "[", "{", "<", "::"];
/// The keywords that are operands.
const CHAIN_KEYWORDS: [&str; 5] = ["class", "false", "super", "this", "true"];

/// `// text`, a space before it and one inside.
pub(super) fn comment_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let text = outline.text(i);
        if outline.kind(i) != Kind::LineComment || !text.starts_with("//") {
            continue;
        }
        let is_first = outline.kind(i - 1) == Kind::Edge;
        if !outline.is_space(i - 1) && !is_first {
            sink.add(outline.start(i), "Missing space before //");
        }
        let is_known = TIGHT_COMMENTS.iter().any(|start| text.starts_with(start));
        if text != "//" && !is_known {
            sink.add(outline.start(i), "Missing space after //");
        }
    }
}

/// No `${name}` where `$name` says the same, and no `toString()` in a template.
pub(super) fn string_template(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let end = outline.partner(i);
        if outline.kind(i) != Kind::TemplateStart || end == 0 {
            continue;
        }
        if let Some(dot) = redundant_to_string(outline, i, end) {
            sink.add(
                outline.start(dot),
                "Redundant \".toString()\" call in string template",
            );
        }
        if has_redundant_braces(outline, i, end) {
            // ktlint reports two characters behind the start of the part before the template
            let part = if outline.kind(i - 1) == Kind::TemplateEnd {
                outline.partner(i - 1)
            } else {
                i - 1
            };
            sink.add(outline.start(part) + 2, "Redundant curly braces");
        }
    }
}

fn is_part_of_name(text: &str) -> bool {
    text == "_" || text.chars().all(char::is_alphanumeric)
}

fn has_redundant_braces(outline: &Outline, start: usize, end: usize) -> bool {
    let name = start + 1;
    let is_name = outline.kind(name) == Kind::Word || outline.keyword(name) == "this";
    let after = end + 1;
    let is_apart = !outline
        .text(after)
        .starts_with(|symbol: char| symbol == '_' || symbol.is_alphanumeric());
    let is_before_text =
        outline.kind(after) == Kind::CloseQuote || (outline.kind(after) == Kind::Text && is_apart);
    name + 1 == end && is_name && is_part_of_name(outline.text(name)) && is_before_text
}

/// The dot of the `.toString()` that ends the template, when the whole template is a chain of calls.
fn redundant_to_string(outline: &Outline, start: usize, end: usize) -> Option<usize> {
    let close = outline.previous_code(end);
    let name = close.checked_sub(2)?;
    let dot = outline.previous_code(name);
    let first = outline.next_code(start);
    let is_call = name > start
        && outline.text_between(name, close) == "toString()"
        && outline.symbol(dot) == ".";
    let is_of_super = outline.keyword(first) == "super" && outline.previous_code(dot) == first;
    if !is_call || is_of_super {
        return None;
    }
    let mut i = first;
    while i < dot {
        if !is_part_of_chain(outline, i) {
            return None;
        }
        i = outline.next_code(outline.partner(i).max(i));
    }
    Some(dot)
}

fn is_part_of_chain(outline: &Outline, i: usize) -> bool {
    let is_joining = matches!(outline.role(i), Role::Infix | Role::Prefix);
    let is_comparison = outline.symbol(i) == "<" && outline.partner(i) == 0;
    let is_in_chain = match outline.kind(i) {
        Kind::Symbol => CHAIN_SYMBOLS.contains(&outline.text(i)),
        Kind::Keyword => CHAIN_KEYWORDS.contains(&outline.text(i)),
        _ => true,
    };
    is_in_chain && !is_joining && !is_comparison
}

/// Whether the expression that ends at `i` is a call no dot leads to: `make()`, not `site.make()`.
fn is_plain_call(outline: &Outline, i: usize) -> bool {
    let is_call = matches!(outline.role_of_opening(i), Role::Arguments | Role::Lambda);
    let mut callee = i;
    while outline.partner(callee) != 0 {
        callee = outline.previous_code(outline.partner(callee));
    }
    let before = outline.symbol(outline.previous_code(callee));
    is_call && !matches!(before, "." | "?.")
}

/// No `()` between a function and the lambda it gets.
pub(super) fn empty_parentheses(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let is_empty_call = outline.role(i) == Role::Arguments && outline.partner(i) == i + 1;
        if !is_empty_call {
            continue;
        }
        let is_after_call = is_plain_call(outline, outline.previous_code(i));
        let mut next = outline.next_code(i + 1);
        let is_on_line = !outline.has_newline_between(i + 1, next);
        let is_labelled = outline.kind(next) == Kind::Word && outline.symbol(next + 1) == "@";
        if is_labelled {
            next = outline.next_code(next + 1);
        }
        while outline.symbol(next) == "@" {
            next = outline.skip_annotation(next, false);
        }
        if outline.role(next) == Role::Lambda && is_on_line && !is_after_call {
            sink.add(
                outline.start(i),
                "Empty parentheses in function call followed by lambda are unnecessary",
            );
        }
    }
}
