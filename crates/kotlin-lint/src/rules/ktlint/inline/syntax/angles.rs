//! Tells the `<` of type lists from the one that compares.

use super::outline::Outline;
use super::roles::{Role, TypeParameterOwner};
use super::token::Kind;

/// Symbols that may stand between the brackets of a type list, brackets excluded.
const TYPE_SYMBOLS: [&str; 9] = [".", ",", "?", "*", ":", "@", "->", "?.", "&"];
/// Words that go on after a type and never start the right side of a comparison.
const WORDS_AFTER_TYPE: [&str; 5] = ["by", "constructor", "get", "set", "where"];
/// Keywords a type follows.
const TYPE_KEYWORDS: [&str; 5] = ["as", "fun", "is", "val", "var"];

/// Pairs the angle brackets of every type list and gives each its role.
pub(super) fn mark(outline: &mut Outline) {
    // The type lists that are open: the closing token of each
    let mut open_until: Vec<usize> = Vec::new();
    for i in 0..outline.len() {
        while open_until.last().is_some_and(|end| *end <= i) {
            open_until.pop();
        }
        if outline.symbol(i) != "<" {
            continue;
        }
        let role = role_of(outline, i, !open_until.is_empty());
        let Some((role, close)) = role.zip(closing_of(outline, i)) else {
            continue;
        };
        if role == Role::CallTypeArguments && compares(outline, close) {
            continue;
        }
        outline.set_role(i, role);
        outline.set_partners(i, close);
        if matches!(role, Role::TypeParameters(_)) {
            mark_bounds(outline, i, close);
        }
        open_until.push(close);
    }
}

/// Marks the colons between type parameters and their bounds: `<T : Any>`.
fn mark_bounds(outline: &mut Outline, open: usize, close: usize) {
    let mut i = outline.next_code(open);
    while i < close {
        if outline.symbol(i) == ":" {
            outline.set_role(i, Role::SpacedColon);
        }
        i = outline.next_code(outline.partner(i).max(i));
    }
}

fn role_of(outline: &Outline, open: usize, is_nested: bool) -> Option<Role> {
    let previous = outline.previous_code(open);
    match outline.keyword(previous) {
        "fun" => return Some(Role::TypeParameters(TypeParameterOwner::Function)),
        "val" | "var" => return Some(Role::TypeParameters(TypeParameterOwner::Property)),
        "super" => return Some(Role::SuperQualifier),
        _ => {}
    }
    if outline.kind(previous) != Kind::Word {
        return None;
    }
    let before = outline.previous_code(previous);
    match outline.keyword(before) {
        "class" | "interface" if outline.symbol(outline.previous_code(before)) != "::" => {
            return Some(Role::TypeParameters(TypeParameterOwner::Class));
        }
        "typealias" => return Some(Role::TypeParameters(TypeParameterOwner::TypeAlias)),
        _ => {}
    }
    if is_nested || is_in_type(outline, previous) {
        return Some(Role::TypeArguments);
    }
    Some(Role::CallTypeArguments)
}

/// Whether the name `i`, before a `<`, is the end of a type rather than of an expression.
fn is_in_type(outline: &Outline, i: usize) -> bool {
    let mut first = i;
    loop {
        let before = outline.previous_code(first);
        if !matches!(outline.symbol(before), "." | "?.") {
            break;
        }
        first = outline.previous_code(before);
    }
    let before = outline.previous_code(first);
    let symbol = outline.symbol(before);
    let is_after_type_parameters = matches!(
        outline.role_of_opening(before),
        Role::TypeParameters(TypeParameterOwner::Function | TypeParameterOwner::Property)
    );
    matches!(symbol, ":" | "as?" | "!is" | "@")
        || TYPE_KEYWORDS.contains(&outline.keyword(before))
        || is_after_type_parameters
}

/// The `>` of the `<` at `open` when only what a type is made of lies between them.
fn closing_of(outline: &Outline, open: usize) -> Option<usize> {
    let mut depth = 1_usize;
    let mut i = open;
    loop {
        i = outline.next_code(i);
        match (outline.kind(i), outline.text(i)) {
            (Kind::Symbol, "<") => depth += 1,
            (Kind::Symbol, ">") => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            (Kind::Symbol, "(") if outline.partner(i) != 0 => i = outline.partner(i),
            (Kind::Symbol, symbol) if TYPE_SYMBOLS.contains(&symbol) => {}
            (Kind::Word, _) | (Kind::Keyword, "in") => {}
            _ => return None,
        }
    }
}

/// Whether what follows `close` makes it the right side of a comparison: `a < b && c > d` read as types.
fn compares(outline: &Outline, close: usize) -> bool {
    let next = outline.next_code(close);
    if outline.has_newline_between(close, next) {
        return false;
    }
    match outline.kind(next) {
        Kind::Word => !WORDS_AFTER_TYPE.contains(&outline.text(next)),
        Kind::Literal | Kind::OpenQuote => true,
        Kind::Keyword => matches!(outline.text(next), "this" | "null" | "true" | "false"),
        Kind::Symbol => outline.text(next) == "-",
        _ => false,
    }
}
