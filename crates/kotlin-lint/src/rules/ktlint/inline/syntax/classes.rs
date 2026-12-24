//! Gives the brackets and colons in the head of a class their roles.

use super::declarations::mark_brace;
use super::functions::mark_parameters;
use super::modifiers::is_modifier;
use super::outline::Outline;
use super::roles::Role;
use super::token::Kind;

/// Symbols that join the next line to an expression.
const CONTINUATIONS: [&str; 5] = [".", "?.", "?:", "&&", "||"];

/// Marks the head of the class, interface or object whose keyword is `keyword`, and its `{`.
pub(super) fn mark_class(outline: &mut Outline, keyword: usize) {
    let mut i = outline.next_code(keyword);
    if outline.kind(i) == Kind::Word {
        i = outline.next_code(i);
    }
    if outline.symbol(i) == "<" && outline.partner(i) != 0 {
        i = outline.next_code(outline.partner(i));
    }
    i = mark_primary_constructor(outline, i);
    if outline.symbol(i) == ":" {
        outline.set_role(i, Role::SpacedColon);
        i = mark_super_types(outline, i);
    }
    if outline.word(i) == "where" {
        i = mark_constraints(outline, i);
    }
    let is_enum =
        outline.text(keyword) == "class" && outline.word(outline.previous_code(keyword)) == "enum";
    let body = if is_enum {
        Role::EnumBody
    } else {
        Role::ClassBody
    };
    mark_brace(outline, i, body);
}

fn mark_primary_constructor(outline: &mut Outline, start: usize) -> usize {
    let mut i = start;
    while outline.symbol(i) == "@" || is_modifier(outline, i) {
        i = if outline.symbol(i) == "@" {
            outline.skip_annotation(i, true)
        } else {
            outline.next_code(i)
        };
    }
    let is_named = outline.word(i) == "constructor";
    if is_named {
        i = outline.next_code(i);
    } else if i != start {
        return start;
    }
    if outline.symbol(i) != "(" || outline.partner(i) == 0 {
        return i;
    }
    if is_named {
        outline.set_role(i, Role::KeywordParameters);
    }
    mark_parameters(outline, i);
    outline.next_code(outline.partner(i))
}

/// Marks the base types behind the colon `i`; returns the token after them.
fn mark_super_types(outline: &mut Outline, colon: usize) -> usize {
    let mut separator = colon;
    loop {
        let first = outline.next_code(separator);
        let end = outline.type_end(first);
        for i in first..=end {
            if outline.role(i) == Role::CallTypeArguments {
                outline.set_role(i, Role::TypeArguments);
            }
        }
        let mut next = outline.next_code(end);
        if outline.symbol(next) == "(" && outline.partner(next) != 0 {
            outline.set_role(next, Role::SuperArguments);
            next = outline.next_code(outline.partner(next));
        }
        if outline.word(next) == "by" {
            next = delegate_end(outline, next);
        }
        if outline.symbol(next) != "," {
            return next;
        }
        separator = next;
    }
}

/// The token after the expression behind `by`: a brace there opens the class.
fn delegate_end(outline: &Outline, keyword: usize) -> usize {
    let mut i = outline.next_code(keyword);
    loop {
        let last = outline.partner(i).max(i);
        let next = outline.next_code(last);
        let is_continued = CONTINUATIONS.contains(&outline.symbol(next));
        let is_new_line = outline.has_newline_between(last, next) && !is_continued;
        let is_end = matches!(outline.symbol(next), "{" | "," | "}" | ")" | "")
            && outline.kind(next) != Kind::Word;
        if is_end || is_new_line || outline.word(next) == "where" {
            return next;
        }
        i = next;
    }
}

/// Marks the colons of `where T : Any, S : T`; returns the token after them.
pub(super) fn mark_constraints(outline: &mut Outline, keyword: usize) -> usize {
    let mut separator = keyword;
    loop {
        let colon = outline.next_code(outline.skip_type_modifiers(outline.next_code(separator)));
        if outline.symbol(colon) != ":" {
            return colon;
        }
        outline.set_role(colon, Role::SpacedColon);
        let next = outline.next_code(outline.type_end(outline.next_code(colon)));
        if outline.symbol(next) != "," {
            return next;
        }
        separator = next;
    }
}
