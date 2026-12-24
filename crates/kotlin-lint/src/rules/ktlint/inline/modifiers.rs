//! `modifier-list-spacing`, `annotation-spacing` and `function-type-modifier-spacing`.

use super::Sink;
use super::syntax::{ModifierList, ModifierPart, Outline, Role};

/// One space behind a modifier, a space or one line break behind an annotation.
pub(super) fn modifier_spacing(outline: &Outline, sink: &mut Sink) {
    for part in outline.modifier_lists.iter().flat_map(|list| &list.parts) {
        let Some(space) = space_after(outline, part) else {
            continue;
        };
        let is_after_comment = outline.is_newline(space) && outline.is_comment(space - 1);
        if is_after_comment {
            continue;
        }
        if let Some(message) = message_for(outline.text(space), part.is_annotation) {
            sink.add(outline.start(space), message);
        }
    }
}

/// What is wrong with `space` behind an annotation or a modifier.
fn message_for(space: &str, is_annotation: bool) -> Option<&'static str> {
    if space == " " {
        return None;
    }
    if !is_annotation {
        return Some("Single whitespace expected after modifier");
    }
    if space.contains("\n\n") || space.contains("\n\r\n") {
        return Some("Single newline expected after annotation");
    }
    (!space.contains('\n')).then_some("Single whitespace or newline expected after annotation")
}

/// The run of spaces behind `part`, the ones before a comment passed over.
fn space_after(outline: &Outline, part: &ModifierPart) -> Option<usize> {
    let next = outline.next_code(part.last);
    (part.last + 1..next).find(|i| outline.is_space(*i) && !outline.is_comment(i + 1))
}

/// An annotation right before what it annotates.
pub(super) fn annotation_spacing(outline: &Outline, sink: &mut Sink) {
    for list in &outline.modifier_lists {
        let Some(end) = list.parts.last().copied() else {
            continue;
        };
        if has_blank_line(outline, list, end) || has_comment_line(outline, list, end) {
            sink.add(
                outline.end(end.last),
                "Annotations should occur immediately before the annotated construct",
            );
        }
    }
}

fn has_blank_line(outline: &Outline, list: &ModifierList, end: ModifierPart) -> bool {
    let annotations = list.parts.iter().filter(|part| part.is_single_annotation);
    let count = annotations.clone().count();
    annotations
        .map(|part| part.last)
        .chain((!end.is_single_annotation).then_some(end.last))
        .filter(|near| outline.is_space(near + 1))
        .take(count)
        .any(|near| outline.text(near + 1).matches('\n').count() > 1)
}

/// Whether a comment on a line of its own stands between the list and what it belongs to.
fn has_comment_line(outline: &Outline, list: &ModifierList, end: ModifierPart) -> bool {
    let has_annotation = list.parts.iter().any(|part| part.is_single_annotation);
    has_annotation
        && (end.last + 1..list.next).any(|i| outline.is_comment(i) && outline.is_newline(i - 1))
}

/// One space between the modifiers of a function type and the type.
pub(super) fn function_type_spacing(outline: &Outline, sink: &mut Sink) {
    for list in outline.modifier_lists.iter().filter(|list| list.is_of_type) {
        let is_single = outline.text(list.next - 1) == " ";
        if starts_function_type(outline, list.next) && !is_single {
            sink.add(
                outline.start(list.next),
                "Expected a single space between the modifier list and the function type",
            );
        }
    }
}

/// Whether a function type starts at `i`, with or without a receiver.
fn starts_function_type(outline: &Outline, i: usize) -> bool {
    let mut part = i;
    loop {
        if outline.role(part) == Role::TypeParametersOfFunction {
            return true;
        }
        let mut next = outline.next_code(outline.partner(part).max(part));
        if outline.symbol(next) == "<" {
            next = outline.next_code(outline.partner(next).max(next));
        }
        while outline.symbol(next) == "?" {
            next = outline.next_code(next);
        }
        if !matches!(outline.symbol(next), "." | "?.") {
            return false;
        }
        part = outline.next_code(next);
    }
}
