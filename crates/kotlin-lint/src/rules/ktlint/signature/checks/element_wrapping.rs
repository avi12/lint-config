//! `parameter-wrapping` and `property-wrapping`: one that is too long breaks after its `:` or `=`, or before its type
//! or value.

use std::ops::Range;

use super::super::Scope;
use super::super::model::{Leaves, width_of};

/// Words that start an expression which is no call, whatever follows them.
const KEYWORDS: [&str; 14] = [
    "if", "when", "while", "do", "for", "try", "object", "fun", "throw", "return", "true", "false",
    "null", "break",
];

/// What the two rules look at in a parameter or a property.
struct Element {
    /// Its first leaf.
    start: usize,
    name: usize,
    colon: Option<usize>,
    of_type: Option<Range<usize>>,
    equals: Option<usize>,
    value: Option<usize>,
    /// Whether the comma after it counts as part of its line.
    is_in_list: bool,
}

pub(super) fn check_parameters(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    for param in model.lists.iter().flat_map(|list| &list.params) {
        // ktlint measures nothing for a parameter that is only a type
        let Some(name) = param.name else {
            continue;
        };
        let element = Element {
            start: param.range.start,
            name,
            colon: param.colon,
            of_type: param.of_type.clone(),
            equals: param.equals,
            value: param.value.as_ref().map(|value| value.start),
            is_in_list: true,
        };
        check_element(scope, &element);
    }
}

pub(super) fn check_properties(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    for property in &model.properties {
        let element = Element {
            start: property.start,
            name: property.name,
            colon: property.colon,
            of_type: property.first_type.clone(),
            equals: property.equals,
            value: property.value,
            is_in_list: false,
        };
        check_element(scope, &element);
    }
}

/// Where the line has to break.
enum Side {
    Before,
    After,
}

fn check_element(scope: &mut Scope<'_, '_>, element: &Element) {
    let leaves = &scope.model.leaves;
    let call = element
        .value
        .and_then(|start| call_end(leaves, start).map(|end| start..end));
    let single = |index: Option<usize>| index.map(|index| index..index + 1);
    let places = [
        (single(element.colon), Side::After, false),
        (element.of_type.clone(), Side::Before, element.is_in_list),
        (single(element.equals), Side::After, element.is_in_list),
        (call, Side::Before, element.is_in_list),
    ];
    let indent = width_of(leaves.indent_of(element.start));
    let first = first_on_line(leaves, element);
    for (place, side, has_comma) in places {
        let Some(place) = place else {
            continue;
        };
        let comma = leaves.code_at(place.end);
        let end = if has_comma && leaves.is_text(comma, ",") {
            comma + 1
        } else {
            place.end
        };
        if indent + width_on_line(leaves, first, end) <= scope.layout.max_line_length {
            continue;
        }
        let offset = leaves.offset(place.start);
        let text = leaves.joined(place.start, place.end);
        let (offset, side) = match side {
            Side::Before => (offset.saturating_sub(1), "before"),
            Side::After => (offset + 1, "after"),
        };
        scope
            .report
            .report_at(offset, format!("Missing newline {side} \"{text}\""));
        return;
    }
}

/// The first leaf of the element on the line of its name.
fn first_on_line(leaves: &Leaves, element: &Element) -> usize {
    (element.start..=element.name)
        .rev()
        .find(|&index| leaves.is_first_on_line(index))
        .unwrap_or(element.start)
}

/// The length of the leaves from `start` up to `end` or the first line break.
fn width_on_line(leaves: &Leaves, start: usize, end: usize) -> usize {
    let stop = (start..end)
        .find(|&index| leaves.is_line_break(index))
        .unwrap_or(end);
    leaves.width(start, stop)
}

/// The index after the value at `start` when all of it is one call, such as `build<Type>(1) { }`.
fn call_end(leaves: &Leaves, start: usize) -> Option<usize> {
    let is_keyword = KEYWORDS.iter().any(|word| leaves.is_text(start, word));
    let mut end = if leaves.is_text(start, "(") {
        leaves.partner(start)? + 1
    } else {
        (leaves.is_word(start) && !is_keyword).then_some(start + 1)?
    };
    let mut has_arguments = false;
    if leaves.is_text(end, "<") {
        end = leaves.call_type_arguments_end(end)?;
        has_arguments = true;
    }
    loop {
        let open = leaves.code_at(end);
        let is_open = leaves.is_text(open, "(") || leaves.is_text(open, "{");
        if !is_open || leaves.spans_lines(end, open) {
            break;
        }
        end = leaves.partner(open)? + 1;
        has_arguments = true;
    }
    (has_arguments && leaves.is_after_expression(leaves.code_at(end))).then_some(end)
}
