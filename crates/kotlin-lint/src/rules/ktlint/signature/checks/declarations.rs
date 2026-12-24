//! `modifier-order`, `no-unit-return`, `no-empty-class-body` and `function-expression-body`.

use std::ops::Range;

use super::super::Scope;
use super::super::model::{Body, Leaves, Modifier, Part};

/// The words ktlint puts in order, in that order; annotations come before all, a context after those.
const ORDER: [&str; 25] = [
    "public",
    "protected",
    "private",
    "internal",
    "expect",
    "actual",
    "final",
    "open",
    "abstract",
    "sealed",
    "const",
    "external",
    "override",
    "lateinit",
    "tailrec",
    "vararg",
    "suspend",
    "inner",
    "enum",
    "annotation",
    "companion",
    "inline",
    "infix",
    "operator",
    "data",
];

/// The rank of an annotation and of a context; the words follow.
const ANNOTATION_RANK: usize = 0;
const CONTEXT_RANK: usize = 1;

/// Where the entry belongs, `None` for one ktlint leaves where it is.
fn rank(leaves: &Leaves, modifier: &Modifier) -> Option<usize> {
    match modifier.part {
        Part::Annotation => Some(ANNOTATION_RANK),
        Part::AnnotationGroup => None,
        Part::Context => Some(CONTEXT_RANK),
        Part::Word => ORDER
            .iter()
            .position(|word| leaves.is_text(modifier.start, word))
            .map(|place| place + CONTEXT_RANK + 1),
    }
}

pub(super) fn check_modifier_order(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    let leaves = &model.leaves;
    for modifiers in &model.modifiers {
        let mut ranked: Vec<(usize, &Modifier)> = modifiers
            .entries
            .iter()
            .filter_map(|entry| rank(leaves, entry).map(|rank| (rank, entry)))
            .collect();
        if ranked.is_sorted_by_key(|(rank, _)| *rank) {
            continue;
        }
        ranked.sort_by_key(|(rank, _)| *rank);
        let has_annotation = ranked
            .first()
            .is_some_and(|(rank, _)| *rank == ANNOTATION_RANK);
        let words = ranked
            .iter()
            .filter(|(rank, _)| *rank != ANNOTATION_RANK)
            .map(|(_, entry)| leaves.joined(entry.start, entry.end));
        let expected: Vec<String> = has_annotation
            .then(|| "@Annotation...".to_owned())
            .into_iter()
            .chain(words)
            .collect();
        scope.flag(
            modifiers.start,
            format!(
                "Incorrect modifier order (should be \"{}\")",
                expected.join(" ")
            ),
        );
    }
}

pub(super) fn check_unit_returns(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    for function in &model.functions {
        let unit = function
            .returns
            .clone()
            .filter(|returns| model.leaves.joined(returns.start, returns.end) == "Unit");
        // `where` constraints in between make ktlint miss the body
        let is_before_block =
            |unit: &Range<usize>| function.body == Body::Block(model.leaves.code_at(unit.end));
        if let Some(unit) = unit.filter(is_before_block) {
            scope.flag(unit.start, "Unnecessary \"Unit\" return type");
        }
    }
}

pub(super) fn check_empty_bodies(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    let leaves = &model.leaves;
    let expressions: Vec<Range<usize>> = model
        .bodies
        .iter()
        .filter(|body| body.declaration.is_none())
        .filter_map(|body| leaves.partner(body.open).map(|close| body.open..close))
        .collect();
    for body in &model.bodies {
        let Some(declaration) = body.declaration else {
            continue;
        };
        let only = (body.open + 1..leaves.len()).find(|&index| !leaves.is_white(index));
        let is_empty = only.is_some() && only == leaves.partner(body.open);
        let is_in_expression = expressions.iter().any(|range| range.contains(&body.open));
        // ktlint finds `companion` only when the modifiers come first, with no comment above them
        let is_companion = model
            .modifiers_at(declaration)
            .is_some_and(|modifiers| modifiers.has_word(leaves, "companion"));
        if is_empty && !is_in_expression && !is_companion {
            scope.flag(body.open, "Unnecessary block (\"{}\")");
        }
    }
}

pub(super) fn check_block_bodies(scope: &mut Scope<'_, '_>) {
    let model = scope.model;
    let leaves = &model.leaves;
    for function in &model.functions {
        let Body::Block(open) = function.body else {
            continue;
        };
        let Some(close) = leaves.partner(open) else {
            continue;
        };
        let first = (open + 1..close).find(|&index| !leaves.is_white(index));
        let Some(first) = first else {
            continue;
        };
        let is_throw = leaves.is_text(first, "throw");
        let returns = (open..close)
            .filter(|&index| leaves.is_text(index, "return"))
            .count();
        let is_single_return = leaves.is_text(first, "return") && returns == 1 && {
            let next = (first + 1..close).find(|&index| !leaves.is_white(index));
            next.is_some()
        };
        if (is_throw || is_single_return) && is_only_statement(scope, first, close) {
            scope.flag(
                open,
                "Function body should be replaced with body expression",
            );
        }
    }
}

/// Whether the jump at `first` reaches up to the `}` at `close`, with no other statement or comment before it.
fn is_only_statement(scope: &Scope<'_, '_>, first: usize, close: usize) -> bool {
    let leaves = &scope.model.leaves;
    let has_comment_at_end = leaves
        .prev_code(close)
        .is_some_and(|last| (last + 1..close).any(|index| leaves.is_comment(index)));
    if has_comment_at_end {
        return false;
    }
    // the parser knows line breaks better, the leaves survive what it cannot read
    if leaves.statement_end(leaves.next_code(first)) == close {
        return true;
    }
    let start = leaves.offset(first);
    let mut node = scope
        .file
        .root()
        .descendant_for_byte_range(start, start + 1);
    // the widest node that starts at the jump is the statement
    while let Some(parent) = node
        .and_then(|found| found.parent())
        .filter(|parent| parent.start_byte() == start)
    {
        node = Some(parent);
    }
    let Some(statement) = node else {
        return false;
    };
    let end = leaves.offset(close);
    let rest = scope.file.text.get(statement.end_byte()..end);
    rest.is_some_and(|rest| rest.trim().is_empty())
}
