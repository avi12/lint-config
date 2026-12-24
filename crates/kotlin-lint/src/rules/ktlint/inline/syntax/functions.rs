//! Gives the brackets and colons in the head of a function, a constructor or an accessor their roles.

use super::classes::mark_constraints;
use super::declarations::mark_brace;
use super::outline::{Function, Outline, ParameterList};
use super::roles::{BlockOwner, Role};
use super::token::Kind;

/// Marks the function whose `fun` is `keyword` and records it.
pub(super) fn mark_function(outline: &mut Outline, keyword: usize) {
    let mut function = Function::default();
    let mut i = outline.next_code(keyword);
    if outline.symbol(i) == "<" && outline.partner(i) != 0 {
        i = outline.next_code(outline.partner(i));
    }
    if outline.symbol(i) != "(" || outline.symbol(outline.next_code(outline.partner(i))) == "." {
        i = mark_function_name(outline, i, &mut function);
    }
    if outline.symbol(i) != "(" || outline.partner(i) == 0 {
        return;
    }
    function.parameters = i;
    mark_parameters(outline, i);
    let after = outline.next_code(outline.partner(i));
    if outline.symbol(after) == ":" {
        function.colon = after;
    }
    let body = mark_body(outline, outline.partner(i));
    match outline.symbol(body) {
        "{" => function.block = body,
        "=" => function.assignment = body,
        _ => {}
    }
    outline.functions.push(function);
}

/// Reads `Receiver.name` from `i`; returns the token after it.
fn mark_function_name(outline: &mut Outline, start: usize, function: &mut Function) -> usize {
    let mut i = outline.skip_type_modifiers(start);
    let mut has_receiver = false;
    loop {
        let after = outline.partner(i).max(i);
        let mut next = outline.next_code(after);
        if outline.symbol(i) != "(" && outline.kind(i) != Kind::Word {
            break;
        }
        let name = i;
        if outline.symbol(next) == "<" && outline.partner(next) != 0 {
            next = outline.next_code(outline.partner(next));
        }
        while outline.symbol(next) == "?" {
            next = outline.next_code(next);
        }
        if !matches!(outline.symbol(next), "." | "?.") {
            // `fun Base.(x: Int)` has no name: this bracket holds the parameters
            if outline.kind(name) == Kind::Word {
                function.name = name;
                i = next;
            }
            break;
        }
        has_receiver = true;
        if outline.symbol(next) == "?." {
            outline.set_role(next, Role::NullableDot);
        }
        i = outline.next_code(next);
    }
    if has_receiver {
        function.receiver = start;
    }
    i
}

/// Marks what follows the parameters that end at `close`: a return type and a block.
fn mark_body(outline: &mut Outline, close: usize) -> usize {
    let mut after = outline.next_code(close);
    if outline.symbol(after) == ":" {
        after = outline.next_code(outline.type_end(outline.next_code(after)));
    }
    if outline.word(after) == "where" {
        after = mark_constraints(outline, after);
    }
    mark_brace(outline, after, Role::Block(BlockOwner::Declaration));
    after
}

/// Records the declared parameters in the bracket at `open`.
pub(super) fn mark_parameters(outline: &mut Outline, open: usize) {
    let close = outline.partner(open);
    if close == 0 {
        return;
    }
    if outline.role(open) != Role::KeywordParameters {
        outline.set_role(open, Role::Parameters);
    }
    outline.parameter_lists.push(ParameterList { open, close });
}

/// Marks the `get` or `set` at `i`, its parameters and its block.
pub(super) fn mark_accessor(outline: &mut Outline, i: usize, open: usize) {
    outline.set_role(i, Role::Accessor);
    if outline.symbol(open) != "(" || outline.partner(open) == 0 {
        return;
    }
    mark_parameters(outline, open);
    mark_body(outline, outline.partner(open));
}

/// Whether `get` or `set` at `i` starts an accessor: it stands behind a property, not in an expression.
pub(super) fn starts_accessor(outline: &Outline, i: usize) -> bool {
    let previous = outline.previous_code(i);
    let is_apart = previous + 1 != i && outline.word(previous) != "by";
    let is_after_property = outline.ends_operand(previous)
        || matches!(outline.symbol(previous), "?" | "*" | ";")
        || matches!(outline.role_of_opening(previous), Role::Block(_));
    is_apart && is_after_property
}

/// Marks the constructor whose parameters open at `open`.
pub(super) fn mark_secondary_constructor(outline: &mut Outline, open: usize) {
    mark_parameters(outline, open);
    let mut after = outline.next_code(outline.partner(open));
    if outline.symbol(after) == ":" {
        outline.set_role(after, Role::SpacedColon);
        let arguments = outline.next_code(outline.next_code(after));
        if outline.symbol(arguments) == "(" && outline.partner(arguments) != 0 {
            outline.set_role(arguments, Role::Arguments);
            after = outline.next_code(outline.partner(arguments));
        }
    }
    mark_brace(outline, after, Role::Block(BlockOwner::Declaration));
}

/// Marks the names behind `val` or `var`, which start at `i`.
pub(super) fn mark_property(outline: &mut Outline, i: usize) {
    if outline.symbol(i) == "(" && outline.symbol(outline.next_code(outline.partner(i))) != "." {
        outline.set_role(i, Role::Destructuring);
        return;
    }
    let mut first = i;
    if outline.symbol(i) == "<" && outline.partner(i) != 0 {
        first = outline.next_code(outline.partner(i));
    }
    mark_function_name(outline, first, &mut Function::default());
}
