//! Finds the modifier lists: annotations, modifier words and contexts in a row before what they belong to.

use super::leaves::Leaves;
use super::types::OPERAND_SEEKERS;

/// One kind of entry in a modifier list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Part {
    /// `@Name(...)`.
    Annotation,
    /// `@[First Second]`.
    AnnotationGroup,
    /// `private`, `override` and the like.
    Word,
    /// `context(...)`.
    Context,
}

/// An entry and the leaves it covers.
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct Modifier {
    /// What it is.
    pub(in super::super) part: Part,
    /// Its first leaf.
    pub(in super::super) start: usize,
    /// The leaf after its last.
    pub(in super::super) end: usize,
}

/// A modifier list.
#[derive(Clone, Debug)]
pub(in super::super) struct Modifiers {
    /// Its entries, in order; never empty.
    pub(in super::super) entries: Vec<Modifier>,
    /// Its first leaf.
    pub(in super::super) start: usize,
    /// The leaf after its last.
    pub(in super::super) end: usize,
    /// The code leaf it stands before.
    pub(in super::super) next: usize,
}

impl Modifiers {
    /// Whether an annotation is among the entries (a `@[...]` group is none to ktlint).
    pub(in super::super) fn has_annotation(&self) -> bool {
        self.entries
            .iter()
            .any(|modifier| modifier.part == Part::Annotation)
    }

    /// Whether the modifier `word` is among the entries.
    pub(in super::super) fn has_word(&self, leaves: &Leaves, word: &str) -> bool {
        self.entries
            .iter()
            .any(|modifier| leaves.is_text(modifier.start, word))
    }
}

/// Every word that modifies a declaration, a parameter or a type.
const WORDS: [&str; 30] = [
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
    "value",
    "noinline",
    "crossinline",
    "reified",
    "fun",
];

/// Leaves after which a modifier list may start on the same line.
const OPENERS: [&str; 9] = ["{", "}", ";", ",", "(", "<", ":", "->", "${"];

/// What a modifier list may stand before when it follows other code on the same line.
const LATE_TARGETS: [&str; 3] = ["constructor", "set", "get"];

/// Leaves after which a context belongs to a function type.
const TYPE_OPENERS: [&str; 5] = [":", "<", "(", ",", "->"];

/// What a declaration starts with.
const DECLARATIONS: [&str; 8] = [
    "fun",
    "val",
    "var",
    "class",
    "interface",
    "object",
    "typealias",
    "constructor",
];

/// Operators spelled as words, which make the word before them a name.
const WORD_OPERATORS: [&str; 3] = ["in", "is", "as"];

/// Every modifier list of the file, in order.
pub(super) fn find(leaves: &Leaves) -> Vec<Modifiers> {
    let mut found = Vec::new();
    let mut cursor = 0;
    while cursor < leaves.len() {
        let modifiers = read(leaves, cursor).filter(|modifiers| is_in_place(leaves, modifiers));
        cursor = modifiers.as_ref().map_or(cursor + 1, |list| list.end);
        found.extend(modifiers);
    }
    found
}

/// The kind of the entry that starts at `index`, if one does.
fn entry_at(leaves: &Leaves, index: usize) -> Option<Part> {
    if leaves.is_annotation(index) {
        // `@file:Name` belongs to the file, not to the declaration below it
        let is_of_file = leaves.is_text(index + 1, "file") && leaves.is_text(index + 2, ":");
        let is_group = leaves.is_text(index + 1, "[") || leaves.is_text(index + 3, "[");
        return match (is_of_file, is_group) {
            (true, _) => None,
            (_, true) => Some(Part::AnnotationGroup),
            _ => Some(Part::Annotation),
        };
    }
    if !leaves.is_word(index) {
        return None;
    }
    let next = leaves.next_code(index);
    match leaves.text(index) {
        "context" => leaves.is_text(next, "(").then_some(Part::Context),
        "fun" => leaves.is_text(next, "interface").then_some(Part::Word),
        word if WORDS.contains(&word) => {
            let is_operand = WORD_OPERATORS.iter().any(|word| leaves.is_text(next, word));
            let is_before_name =
                (leaves.is_word(next) && !is_operand) || leaves.is_annotation(next);
            let is_function_type = word == "suspend" && leaves.is_text(next, "(");
            (is_before_name || is_function_type).then_some(Part::Word)
        }
        _ => None,
    }
}

fn entry_end(leaves: &Leaves, index: usize, part: Part) -> usize {
    match part {
        Part::Annotation | Part::AnnotationGroup => leaves.annotation_end(index),
        Part::Word => index + 1,
        Part::Context => {
            let open = leaves.next_code(index);
            leaves.partner(open).unwrap_or(open) + 1
        }
    }
}

fn read(leaves: &Leaves, start: usize) -> Option<Modifiers> {
    let mut entries: Vec<Modifier> = Vec::new();
    let mut cursor = start;
    while let Some(part) = entry_at(leaves, cursor) {
        let end = entry_end(leaves, cursor, part);
        entries.push(Modifier {
            part,
            start: cursor,
            end,
        });
        cursor = leaves.code_at(end);
    }
    let end = entries.last()?.end;
    Some(Modifiers {
        entries,
        start,
        end,
        next: cursor,
    })
}

/// Whether the words can be modifiers where they stand, rather than names in an expression.
fn is_in_place(leaves: &Leaves, modifiers: &Modifiers) -> bool {
    let first = modifiers.start;
    let Some(before) = leaves.prev_code(first) else {
        return true;
    };
    let is_after = |marks: &[&str]| marks.iter().any(|mark| leaves.is_text(before, mark));
    let is_before = |words: &[&str]| {
        words
            .iter()
            .any(|word| leaves.is_text(modifiers.next, word))
    };
    if leaves.is_text(first, "context") {
        return is_before(&DECLARATIONS) || is_after(&TYPE_OPENERS);
    }
    if leaves.is_annotation(first) || is_before(&LATE_TARGETS) || is_after(&OPENERS) {
        return true;
    }
    let is_after_import =
        leaves.is_text(before, "*") && before > 0 && leaves.is_text(before - 1, ".");
    let is_operand = is_after(&OPERAND_SEEKERS) && !is_after_import;
    leaves.spans_lines(before + 1, first) && !is_operand
}
