//! The four `*-comment` rules: a comment does not sit inside a type argument, a parameter or an argument.

use std::collections::HashSet;
use std::ops::Range;

use super::super::Scope;
use super::super::model::{Kind, Leaves};

const IN_PROJECTION: &str = "A (block or EOL) comment inside or on same line after a 'type_projection' is not allowed. It may be placed on a separate line above.";
const IN_TYPE_ARGUMENTS: &str =
    "A comment in a 'type_argument_list' is only allowed when placed on a separate line";
const IN_TYPE_PARAMETER: &str = "A (block or EOL) comment inside or on same line after a 'type_parameter' is not allowed. It may be placed on a separate line above.";
// ktlint says `value_argument_list` here too
const IN_TYPE_PARAMETERS: &str =
    "A comment in a 'value_argument_list' is only allowed when placed on a separate line";
const IN_VALUE_ARGUMENT: &str = "A (block or EOL) comment inside or on same line after a 'value_argument' is not allowed. It may be placed on a separate line above.";
const IN_VALUE_PARAMETER: &str = "A comment inside or on same line after a 'value_parameter' is not allowed. It may be placed on a separate line above.";

/// What an item of a `<...>` list takes, and which part of it is a type, whose comments are its own.
struct Item {
    range: Range<usize>,
    of_type: Range<usize>,
}

pub(super) fn check_type_arguments(scope: &mut Scope<'_, '_>) {
    let leaves = &scope.model.leaves;
    for open in 0..leaves.len() {
        if !leaves.is_text(open, "<") || is_type_parameter_list(leaves, open) {
            continue;
        }
        let Some(end) = leaves.call_type_arguments_end(open) else {
            continue;
        };
        if !has_comment(leaves, open..end) {
            continue;
        }
        let items = items_of(leaves, open..end, |leaves, start| {
            let after = leaves.projection_end(start).unwrap_or(start + 1);
            Item {
                range: start..after,
                of_type: leaves.projection_type(start)..after,
            }
        });
        report_items(scope, open..end, &items, (IN_PROJECTION, IN_TYPE_ARGUMENTS));
    }
}

pub(super) fn check_type_parameters(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    let leaves = &model.leaves;
    for open in 0..leaves.len() {
        if !leaves.is_text(open, "<") || !is_type_parameter_list(leaves, open) {
            continue;
        }
        let Some(end) = leaves.type_parameters_end(open) else {
            continue;
        };
        if !has_comment(leaves, open..end) {
            continue;
        }
        let items = items_of(leaves, open..end, |leaves, start| {
            let mut name = model
                .modifiers_at(start)
                .map_or(start, |modifiers| modifiers.next);
            name = leaves.projection_type(name);
            let colon = leaves.next_code(name);
            let bound = leaves.next_code(colon);
            let after = leaves
                .type_end(bound)
                .filter(|_| leaves.is_text(colon, ":"));
            Item {
                range: start..after.unwrap_or(name + 1),
                of_type: after.map_or(name..name, |after| bound..after),
            }
        });
        report_items(
            scope,
            open..end,
            &items,
            (IN_TYPE_PARAMETER, IN_TYPE_PARAMETERS),
        );
    }
}

fn has_comment(leaves: &Leaves, mut range: Range<usize>) -> bool {
    range.any(|index| leaves.is_comment(index))
}

/// Whether the `<` at `open` declares type parameters rather than giving type arguments.
fn is_type_parameter_list(leaves: &Leaves, open: usize) -> bool {
    let Some(before) = leaves.prev_code(open) else {
        return false;
    };
    let is_any =
        |index: usize, words: &[&str]| words.iter().any(|word| leaves.is_text(index, word));
    let is_after_keyword = is_any(before, &["fun", "val", "var"]);
    let is_after_type_name = leaves
        .prev_code(before)
        .is_some_and(|keyword| is_any(keyword, &["class", "interface", "typealias"]));
    is_after_keyword || is_after_type_name
}

/// The items of the `<...>` in `list`, each read by `read` from its first code leaf.
fn items_of(
    leaves: &Leaves,
    list: Range<usize>,
    read: impl Fn(&Leaves, usize) -> Item,
) -> Vec<Item> {
    let mut items = Vec::new();
    let mut cursor = leaves.next_code(list.start);
    while cursor + 1 < list.end {
        let item = read(leaves, cursor);
        cursor = leaves.next_code(leaves.code_at(item.range.end.max(cursor + 1)));
        items.push(item);
    }
    items
}

/// Reports the comments of the `<...>` in `list`: inside an item with the first message, between two of them on the
/// line of other code with the second.
fn report_items(
    scope: &mut Scope<'_, '_>,
    list: Range<usize>,
    items: &[Item],
    (inside, between): (&str, &str),
) {
    let leaves = &scope.model.leaves;
    for index in list {
        let is_plain = matches!(
            leaves.kind(index),
            Some(Kind::LineComment | Kind::BlockComment)
        );
        if !is_plain {
            continue;
        }
        let item = items.iter().find(|item| item.range.contains(&index));
        match item {
            Some(item) if item.of_type.contains(&index) => {}
            Some(_) => scope.flag(index, inside),
            None if !leaves.is_first_on_line(index) => scope.flag(index, between),
            None => {}
        }
    }
}

pub(super) fn check_value_arguments(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    let leaves = &model.leaves;
    let parameter_lists: HashSet<usize> = model.lists.iter().map(|list| list.range.start).collect();
    for index in 0..leaves.len() {
        let in_arguments = leaves.is_comment(index)
            && leaves
                .outer(index)
                .is_some_and(|open| leaves.is_text(open, "(") && !parameter_lists.contains(&open));
        if in_arguments && is_in_argument(leaves, index) {
            scope.flag(index, IN_VALUE_ARGUMENT);
        }
    }
}

/// Whether the comment at `index` stands in `name = *value`, before the value.
fn is_in_argument(leaves: &Leaves, index: usize) -> bool {
    let Some(before) = leaves.prev_code(index) else {
        return false;
    };
    let starts_argument = |index: usize| {
        leaves
            .prev_code(index)
            .is_some_and(|before| leaves.is_text(before, "(") || leaves.is_text(before, ","))
    };
    let is_after_equals = |equals: usize| {
        let name = leaves.prev_code(equals);
        leaves.is_text(equals, "=")
            && name.is_some_and(|name| leaves.is_word(name) && starts_argument(name))
    };
    let is_after_name = leaves.is_word(before)
        && starts_argument(before)
        && leaves.is_text(leaves.next_code(index), "=");
    let is_after_spread = leaves.is_text(before, "*")
        && (starts_argument(before) || leaves.prev_code(before).is_some_and(is_after_equals));
    is_after_name || is_after_spread || is_after_equals(before)
}

pub(super) fn check_value_parameters(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    let leaves = &model.leaves;
    for param in model.lists.iter().flat_map(|list| &list.params) {
        for index in param
            .range
            .clone()
            .filter(|&index| leaves.is_comment(index))
        {
            let is_leading_doc =
                index == param.range.start && leaves.kind(index) == Some(Kind::Doc);
            let is_in_destructuring = leaves.outer(index) != leaves.outer(param.range.start);
            let is_in_part = [&Some(param.modifiers.clone()), &param.of_type, &param.value]
                .into_iter()
                .flatten()
                .any(|part| part.contains(&index));
            if !is_leading_doc && !is_in_part && !is_in_destructuring {
                scope.flag(index, IN_VALUE_PARAMETER);
            }
        }
    }
}
