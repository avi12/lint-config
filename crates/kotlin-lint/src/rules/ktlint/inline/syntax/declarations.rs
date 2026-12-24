//! Walks the code once and gives every bracket and colon its role, the heads of declarations included.

use super::classes::mark_class;
use super::functions::{
    mark_accessor, mark_function, mark_parameters, mark_property, mark_secondary_constructor,
    starts_accessor,
};
use super::lambdas;
use super::modifiers::is_modifier;
use super::outline::{Outline, ParameterList};
use super::roles::{BlockOwner, Role};
use super::token::Kind;

/// Soft keywords that never stand between two operands.
const NEVER_INFIX: [&str; 9] = [
    "by",
    "catch",
    "constructor",
    "context",
    "finally",
    "get",
    "init",
    "set",
    "where",
];
/// Operators that also stand in front of an operand.
const PREFIX_OPERATORS: [&str; 7] = ["!", "!!", "+", "-", "*", "++", "--"];

/// Marks every token of `outline`.
pub(super) fn mark(outline: &mut Outline) {
    let mut open: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < outline.len() {
        if !outline.is_code(i) {
            i += 1;
            continue;
        }
        if open.last().is_some_and(|last| outline.partner(*last) == i) {
            open.pop();
        }
        let owner = open.last().copied().unwrap_or_default();
        match outline.kind(i) {
            Kind::Keyword => mark_keyword(outline, i),
            Kind::Word => mark_word(outline, i, owner),
            Kind::Symbol => mark_symbol(outline, i, owner),
            _ => {}
        }
        let is_opening = matches!(outline.symbol(i), "(" | "[" | "{") && outline.partner(i) != 0;
        if is_opening {
            open.push(i);
        }
        i += 1;
    }
}

fn mark_keyword(outline: &mut Outline, i: usize) {
    let is_reference = outline.symbol(outline.previous_code(i)) == "::";
    if is_reference {
        return;
    }
    let next = outline.next_code(i);
    match outline.text(i) {
        "fun" if outline.keyword(next) != "interface" => mark_function(outline, i),
        "class" | "interface" | "object" => mark_class(outline, i),
        "if" => mark_controlled(
            outline,
            next,
            Role::IfCondition,
            Role::Block(BlockOwner::Then),
        ),
        "while" | "for" => mark_controlled(
            outline,
            next,
            Role::Condition,
            Role::Block(BlockOwner::Other),
        ),
        "when" => {
            mark_controlled(outline, next, Role::Condition, Role::WhenBody);
            mark_brace(outline, next, Role::WhenBody);
        }
        "else" => mark_brace(outline, next, Role::Block(BlockOwner::Else)),
        "do" => mark_brace(outline, next, Role::Block(BlockOwner::Other)),
        "try" => mark_brace(outline, next, Role::Block(BlockOwner::Try)),
        "val" | "var" => mark_property(outline, next),
        _ => {}
    }
}

/// Gives the `{` at `i`, if there is one, its role.
pub(super) fn mark_brace(outline: &mut Outline, i: usize, role: Role) {
    if outline.symbol(i) == "{" {
        outline.set_role(i, role);
    }
}

/// Marks the head at `open` and the braces behind it.
fn mark_controlled(outline: &mut Outline, open: usize, head: Role, body: Role) {
    if outline.symbol(open) != "(" || outline.partner(open) == 0 {
        return;
    }
    outline.set_role(open, head);
    let after = outline.next_code(outline.partner(open));
    mark_brace(outline, after, body);
}

fn mark_word(outline: &mut Outline, i: usize, owner: usize) {
    let next = outline.next_code(i);
    let previous = outline.previous_code(i);
    let is_in_class = matches!(outline.role(owner), Role::ClassBody | Role::EnumBody);
    let is_after_brace = outline.symbol(previous) == "}";
    match (outline.text(i), outline.symbol(next)) {
        ("catch", "(") if is_after_brace => {
            outline.set_role(i, Role::Clause);
            mark_parameters(outline, next);
            let after = outline.next_code(outline.partner(next));
            mark_brace(outline, after, Role::Block(BlockOwner::Catch));
            return;
        }
        ("finally", "{") if is_after_brace => {
            outline.set_role(i, Role::Clause);
            outline.set_role(next, Role::Block(BlockOwner::Finally));
            return;
        }
        ("init", "{") if is_in_class => {
            outline.set_role(next, Role::Block(BlockOwner::Declaration));
            return;
        }
        ("constructor", "(") if is_in_class && outline.role(next) == Role::Plain => {
            mark_secondary_constructor(outline, next);
            return;
        }
        ("get" | "set", _) if (is_in_class || owner == 0) && starts_accessor(outline, i) => {
            mark_accessor(outline, i, next);
            return;
        }
        _ => {}
    }
    let is_in_annotations = outline.symbol(owner) == "["
        && (outline.symbol(outline.previous_code(owner)) == "@"
            || outline.role(outline.previous_code(owner)) == Role::TargetColon);
    if !is_in_annotations && is_infix(outline, i, previous, next) {
        outline.set_role(i, Role::Infix);
    }
}

fn is_infix(outline: &Outline, i: usize, previous: usize, next: usize) -> bool {
    let is_name = !NEVER_INFIX.contains(&outline.text(i));
    let is_after_operand = outline.ends_operand(previous)
        && !NEVER_INFIX.contains(&outline.word(previous))
        && !is_modifier(outline, previous)
        && !is_annotation_name(outline, previous)
        && !outline.has_newline_between(previous, i);
    let can_start_operand = match outline.kind(next) {
        Kind::Word | Kind::Literal | Kind::OpenQuote => true,
        Kind::Keyword => !matches!(outline.text(next), "in" | "is" | "as" | "else"),
        Kind::Symbol => matches!(
            outline.text(next),
            "(" | "{" | "-" | "!" | "+" | "++" | "--" | "::"
        ),
        _ => false,
    };
    // `a foo (x) { }` and `private lateinit var` hold two names in a row as well
    let is_apart = previous + 1 != i;
    is_name && is_after_operand && can_start_operand && is_apart
}

/// Whether the name `i` ends the name of an annotation.
fn is_annotation_name(outline: &Outline, i: usize) -> bool {
    let mut first = i;
    let mut before = outline.previous_code(first);
    while outline.symbol(before) == "." {
        first = outline.previous_code(before);
        before = outline.previous_code(first);
    }
    outline.symbol(before) == "@" || outline.role(before) == Role::TargetColon
}

fn mark_symbol(outline: &mut Outline, i: usize, owner: usize) {
    let previous = outline.previous_code(i);
    let symbol = outline.text(i);
    if PREFIX_OPERATORS.contains(&symbol) {
        if is_prefix(outline, i, previous, owner) {
            outline.set_role(i, Role::Prefix);
        }
        return;
    }
    match symbol {
        "?." if outline.symbol(outline.next_code(i)) == "(" => {
            outline.set_role(i, Role::NullableDot);
        }
        "@" => mark_annotation(outline, i),
        ":" => mark_colon(outline, i, previous),
        "{" if outline.role(i) == Role::Plain => mark_free_brace(outline, i, previous, owner),
        "(" if outline.role(i) == Role::Plain && outline.partner(i) != 0 => {
            mark_free_parenthesis(outline, i, previous, owner);
        }
        _ => {}
    }
}

fn mark_annotation(outline: &mut Outline, i: usize) {
    let is_label = outline.kind(i - 1) == Kind::Word;
    if is_label {
        return;
    }
    let last = outline.previous_code(outline.skip_annotation(i, true));
    if outline.symbol(last) == ")" {
        outline.set_role(outline.partner(last), Role::AnnotationArguments);
    }
}

fn is_prefix(outline: &Outline, i: usize, previous: usize, owner: usize) -> bool {
    if !outline.ends_operand(previous) {
        return true;
    }
    let starts_line = outline.has_newline_between(previous, i);
    let is_in_brackets = matches!(outline.symbol(owner), "(" | "[");
    let can_start_statement = !matches!(outline.text(i), "!!" | "*");
    starts_line && !is_in_brackets && can_start_statement
}

fn mark_colon(outline: &mut Outline, i: usize, previous: usize) {
    let before = outline.previous_code(previous);
    if outline.symbol(before) == "@" && before + 1 == previous {
        outline.set_role(i, Role::TargetColon);
    }
}

fn mark_free_brace(outline: &mut Outline, i: usize, previous: usize, owner: usize) {
    let is_enum_entry = outline.role(owner) == Role::EnumBody
        && matches!(outline.kind(previous), Kind::Word | Kind::Symbol)
        && !matches!(outline.symbol(previous), "=" | "{" | "->");
    if is_enum_entry && !is_in_enum_members(outline, owner, i) {
        outline.set_role(i, Role::ClassBody);
        return;
    }
    let is_branch = outline.role(owner) == Role::WhenBody && outline.symbol(previous) == "->";
    if is_branch {
        outline.set_role(i, Role::Block(BlockOwner::Other));
        return;
    }
    outline.set_role(i, Role::Lambda);
    lambdas::mark_parameters(outline, i);
}

/// Whether `i` stands behind the `;` that ends the entries of the enum body at `owner`.
fn is_in_enum_members(outline: &Outline, owner: usize, i: usize) -> bool {
    let mut next = outline.next_code(owner);
    while next < i {
        if outline.symbol(next) == ";" {
            return true;
        }
        next = outline.next_code(outline.partner(next).max(next));
    }
    false
}

fn mark_free_parenthesis(outline: &mut Outline, i: usize, previous: usize, owner: usize) {
    let close = outline.partner(i);
    let is_before_arrow = outline.symbol(outline.next_code(close)) == "->";
    let is_when_condition = outline.role(owner) == Role::WhenBody
        && (matches!(outline.symbol(previous), "{" | "}" | ",")
            || outline.has_newline_between(previous, i));
    if is_before_arrow && !is_when_condition {
        outline.set_role(i, Role::TypeParametersOfFunction);
        outline
            .parameter_lists
            .push(ParameterList { open: i, close });
        return;
    }
    let is_call = outline.ends_operand(previous)
        && outline.role(previous) != Role::Infix
        && !outline.has_newline_between(previous, i);
    outline.set_role(
        i,
        if is_call {
            Role::Arguments
        } else {
            Role::Group
        },
    );
}
