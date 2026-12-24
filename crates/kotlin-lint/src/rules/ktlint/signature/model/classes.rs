//! Reads the headers of classes and interfaces, and finds the bodies of every type.

use std::ops::Range;

use super::Model;
use super::binding::{self, Above};
use super::functions::constraints_end;
use super::leaves::Leaves;
use super::params::{Owner, ParamList};

/// One supertype.
#[derive(Clone, Debug)]
pub(in super::super) struct Supertype {
    /// The leaves it covers.
    pub(in super::super) range: Range<usize>,
    /// The `(` of its arguments, when it calls a constructor.
    pub(in super::super) arguments: Option<usize>,
    /// The white space between its name and its arguments.
    pub(in super::super) gap: Option<usize>,
}

/// A class or an interface.
#[derive(Clone, Debug)]
pub(in super::super) struct Class {
    /// The leaves it covers, the comments that belong to it included.
    pub(in super::super) range: Range<usize>,
    /// Its `class` or `interface`.
    pub(in super::super) keyword: usize,
    /// Whether `constructor` stands before its parameters.
    pub(in super::super) has_constructor_word: bool,
    /// The parameters of its primary constructor.
    pub(in super::super) list: Option<ParamList>,
    /// The `:` before its supertypes.
    pub(in super::super) colon: Option<usize>,
    /// Its supertypes.
    pub(in super::super) supertypes: Vec<Supertype>,
    /// The `{` of its body.
    pub(in super::super) body: Option<usize>,
}

/// The body of a class, an interface, an object or an enum entry.
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct TypeBody {
    /// Its `{`.
    pub(in super::super) open: usize,
    /// The first leaf of the declaration; `None` for an object expression.
    pub(in super::super) declaration: Option<usize>,
}

/// Leaves after which a `{` is an operand rather than a class body.
const OPERATORS: [&str; 8] = ["by", "=", "?:", "+", "&&", "||", "==", "else"];

/// Leaves that end the expression a class delegates to.
const DELEGATE_ENDS: [&str; 4] = [",", "where", ")", "}"];

impl Model {
    /// The class whose `class` or `interface` is at `keyword`.
    pub(super) fn read_class(&self, keyword: usize) -> Option<Class> {
        let leaves = &self.leaves;
        let is_reference = keyword > 0 && leaves.is_text(keyword - 1, "::");
        let name = leaves.next_code(keyword);
        if is_reference || !leaves.is_word(name) {
            return None;
        }
        let mut end = name + 1;
        let angle = leaves.code_at(end);
        if leaves.is_text(angle, "<") {
            end = leaves.type_parameters_end(angle)?;
        }
        let mut cursor = leaves.code_at(end);
        cursor = self
            .modifiers_at(cursor)
            .map(|modifiers| modifiers.next)
            .filter(|&next| leaves.is_text(next, "constructor"))
            .unwrap_or(cursor);
        let has_constructor_word = leaves.is_text(cursor, "constructor");
        if has_constructor_word {
            cursor = leaves.next_code(cursor);
        }
        let mut list = None;
        if leaves.is_text(cursor, "(") {
            list = self.read_params(cursor, Owner::Declaration);
            end = leaves.partner(cursor)? + 1;
        }
        let (colon, supertypes) = self.read_supertypes(end);
        end = supertypes.last().map_or(end, |last| last.range.end);
        end = constraints_end(leaves, end);
        let brace = leaves.code_at(end);
        let body = leaves.is_text(brace, "{").then_some(brace);
        if let Some(open) = body {
            end = leaves.partner(open)? + 1;
        }
        Some(Class {
            range: self.declaration_start(keyword)..binding::end_of(leaves, end),
            keyword,
            has_constructor_word,
            list,
            colon,
            supertypes,
            body,
        })
    }

    /// The first leaf of the declaration at `keyword`, with its modifiers and the comments that belong to it.
    fn declaration_start(&self, keyword: usize) -> usize {
        binding::start_of(&self.leaves, self.first_code_of(keyword), Above::Any)
    }

    /// The `:` that follows `end`, if one does, and the supertypes after it.
    fn read_supertypes(&self, end: usize) -> (Option<usize>, Vec<Supertype>) {
        let leaves = &self.leaves;
        let colon = leaves.code_at(end);
        let mut found = Vec::new();
        if !leaves.is_text(colon, ":") {
            return (None, found);
        }
        let mut separator = colon;
        while let Some(supertype) = read_supertype(leaves, leaves.next_code(separator)) {
            separator = leaves.code_at(supertype.range.end);
            found.push(supertype);
            if !leaves.is_text(separator, ",") {
                break;
            }
        }
        (Some(colon), found)
    }

    /// The supertypes and the body of the object or object expression whose `object` is at `keyword`.
    pub(super) fn read_object(&self, keyword: usize) -> (Vec<Supertype>, Option<TypeBody>) {
        let leaves = &self.leaves;
        let mut end = keyword + 1;
        let name = leaves.code_at(end);
        if leaves.is_word(name) {
            end = name + 1;
        }
        let (_, supertypes) = self.read_supertypes(end);
        end = supertypes.last().map_or(end, |last| last.range.end);
        let open = leaves.code_at(end);
        if !leaves.is_text(open, "{") {
            return (supertypes, None);
        }
        let is_companion = self
            .modifiers_before(keyword)
            .is_some_and(|modifiers| modifiers.has_word(leaves, "companion"));
        let is_declaration = leaves.is_word(name) || is_companion;
        let body = TypeBody {
            open,
            declaration: is_declaration.then(|| self.declaration_start(keyword)),
        };
        (supertypes, Some(body))
    }

    /// Adds the arguments and the bodies of the entries of the enum whose `{` is at `open`.
    pub(super) fn add_enum_entries(&mut self, open: usize) {
        let leaves = &self.leaves;
        let close = leaves.partner(open).unwrap_or(leaves.len());
        let mut cursor = open + 1;
        while cursor < close && !leaves.is_text(cursor, ";") {
            if leaves.is_text(cursor, "(") {
                self.constructor_calls.insert(cursor);
            } else if leaves.is_text(cursor, "{") {
                self.bodies.push(TypeBody {
                    open: cursor,
                    declaration: Some(cursor),
                });
            }
            cursor = leaves.after_group(cursor);
        }
    }
}

fn read_supertype(leaves: &Leaves, start: usize) -> Option<Supertype> {
    let mut end = leaves.type_end(start)?;
    let next = leaves.code_at(end);
    let is_call = leaves.is_text(next, "(");
    let gap = (is_call && leaves.is_white(end)).then_some(end);
    if is_call {
        end = leaves.partner(next)? + 1;
    } else if leaves.is_text(next, "by") {
        end = delegate_end(leaves, leaves.next_code(next));
    }
    Some(Supertype {
        range: start..end,
        arguments: is_call.then_some(next),
        gap,
    })
}

/// The index after the expression that follows `by`: a `{` after an operand is the body of the class.
fn delegate_end(leaves: &Leaves, start: usize) -> usize {
    let mut cursor = start;
    let mut end = start;
    while cursor < leaves.len() {
        let is_operand_next = leaves
            .prev_code(cursor)
            .is_some_and(|before| OPERATORS.iter().any(|mark| leaves.is_text(before, mark)));
        let is_class_body = leaves.is_text(cursor, "{") && !is_operand_next;
        if is_class_body
            || DELEGATE_ENDS
                .iter()
                .any(|mark| leaves.is_text(cursor, mark))
        {
            break;
        }
        if leaves.is_text(cursor, "object") {
            // its own body comes first
            let body = (cursor..leaves.len()).find(|&index| leaves.is_text(index, "{"));
            cursor = body.unwrap_or(cursor);
        }
        end = leaves.after_group(cursor);
        cursor = leaves.code_at(end);
        if !leaves.is_text(cursor, "{") && leaves.is_after_expression(cursor) {
            break;
        }
    }
    end
}
