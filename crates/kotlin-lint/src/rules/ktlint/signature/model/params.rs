//! Reads the parameter lists: of functions, constructors, lambdas and function types.

use std::ops::Range;

use super::Model;
use super::binding::{self, Above};
use super::leaves::Leaves;

/// What a parameter list belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Owner {
    /// A function, a constructor, a setter or a `catch`.
    Declaration,
    /// `{ first, second -> }`.
    Lambda,
    /// `(First, Second) -> Third`.
    FunctionType,
    /// `context(first: First)`, which ktlint does not count as a parameter list.
    Context,
    /// The variable of a `for`, which is a parameter without a list.
    Loop,
}

impl Owner {
    /// Whether ktlint has a parameter list there.
    pub(in super::super) fn has_list(self) -> bool {
        !matches!(self, Self::Context | Self::Loop)
    }
}

/// One parameter.
#[derive(Clone, Debug, Default)]
pub(in super::super) struct Param {
    /// The leaves it covers, the comments that belong to it included.
    pub(in super::super) range: Range<usize>,
    /// The leaves of its modifiers.
    pub(in super::super) modifiers: Range<usize>,
    /// Its name, when it has one.
    pub(in super::super) name: Option<usize>,
    /// The `:` before its type.
    pub(in super::super) colon: Option<usize>,
    /// The leaves of its type.
    pub(in super::super) of_type: Option<Range<usize>>,
    /// The `=` before its default value.
    pub(in super::super) equals: Option<usize>,
    /// The leaves of its default value.
    pub(in super::super) value: Option<Range<usize>>,
    /// Whether it has an annotation of its own.
    pub(in super::super) is_annotated: bool,
}

/// A parameter list.
#[derive(Clone, Debug)]
pub(in super::super) struct ParamList {
    /// What it belongs to.
    pub(in super::super) owner: Owner,
    /// Its leaves, from `(` to `)` where it has them.
    pub(in super::super) range: Range<usize>,
    /// Its `)`; a lambda has none.
    pub(in super::super) close: Option<usize>,
    /// Its parameters, in order.
    pub(in super::super) params: Vec<Param>,
}

impl Model {
    /// The parameter list whose `(` is at `open`.
    pub(super) fn read_params(&self, open: usize, owner: Owner) -> Option<ParamList> {
        let leaves = &self.leaves;
        let close = leaves.partner(open)?;
        let mut params = Vec::new();
        let mut cursor = leaves.next_code(open);
        while cursor < close {
            let mut param = self.read_param(cursor, close, owner);
            let comma = param.range.end;
            let last = leaves.prev_code(comma).map_or(comma, |before| before + 1);
            let start = binding::start_of(leaves, cursor, Above::Doc);
            param.range = start..binding::end_of(leaves, last.max(cursor + 1));
            params.push(param);
            cursor = leaves.next_code(comma);
        }
        Some(ParamList {
            owner,
            range: open..close + 1,
            close: Some(close),
            params,
        })
    }

    /// Reads the parameter at the code leaf `first`; its range ends at the `,` or `limit` after it.
    fn read_param(&self, first: usize, limit: usize, owner: Owner) -> Param {
        let leaves = &self.leaves;
        let mut param = Param {
            modifiers: first..first,
            ..Param::default()
        };
        let mut cursor = first;
        if let Some(modifiers) = self.modifiers_at(first) {
            param.modifiers = first..modifiers.end;
            param.is_annotated = modifiers.has_annotation();
            cursor = modifiers.next;
        }
        if leaves.is_text(cursor, "val") || leaves.is_text(cursor, "var") {
            cursor = leaves.next_code(cursor);
        }
        let colon = leaves.next_code(cursor);
        let is_named =
            leaves.is_word(cursor) && (owner == Owner::Declaration || leaves.is_text(colon, ":"));
        let mut type_start = Some(first);
        if is_named {
            param.name = Some(cursor);
            param.colon = leaves.is_text(colon, ":").then_some(colon);
            type_start = param.colon.map(|colon| leaves.next_code(colon));
            cursor = colon;
        } else {
            // a type without a name: what stands before it is part of the type
            param.modifiers = first..first;
            param.is_annotated = false;
        }
        let type_end = type_start.and_then(|start| leaves.type_end(start));
        if let (Some(start), Some(end)) = (type_start, type_end) {
            param.of_type = Some(start..end);
            cursor = leaves.code_at(end);
        }
        if cursor < limit && leaves.is_text(cursor, "=") {
            let start = leaves.next_code(cursor);
            let end = leaves.expression_end(start, limit);
            let last = leaves.prev_code(end).map_or(start, |before| before + 1);
            param.equals = Some(cursor);
            param.value = Some(start..last.max(start));
            cursor = end;
        }
        param.range = first..leaves.expression_end(cursor, limit);
        param
    }

    /// The variable of the `for` whose `(` is at `open`.
    pub(super) fn read_loop_variable(&self, open: usize) -> Option<ParamList> {
        let leaves = &self.leaves;
        let close = leaves.partner(open)?;
        let first = leaves.next_code(open);
        let start = self
            .modifiers_at(first)
            .map_or(first, |modifiers| modifiers.next);
        let mut variable = read_lambda_param(leaves, start)?;
        variable.modifiers = first..start;
        variable.range.start = first;
        Some(ParamList {
            owner: Owner::Loop,
            range: open..close + 1,
            close: Some(close),
            params: vec![variable],
        })
    }

    /// The parameters of the lambda whose `{` is at `open`, when it names any.
    pub(super) fn read_lambda_params(&self, open: usize) -> Option<ParamList> {
        let leaves = &self.leaves;
        let is_when = leaves
            .prev_code(open)
            .is_some_and(|before| is_when_header(leaves, before));
        let first = leaves.next_code(open);
        if is_when || leaves.is_text(first, "->") {
            return None;
        }
        let mut params = Vec::new();
        let mut cursor = first;
        while !leaves.is_text(cursor, "->") {
            let param = read_lambda_param(leaves, cursor)?;
            let next = leaves.code_at(param.range.end);
            params.push(param);
            cursor = if leaves.is_text(next, ",") {
                leaves.next_code(next)
            } else {
                leaves.is_text(next, "->").then_some(next)?
            };
        }
        let end = leaves.prev_code(cursor)? + 1;
        Some(ParamList {
            owner: Owner::Lambda,
            range: first..end,
            close: None,
            params,
        })
    }

    /// Whether the `(` at `open`, whose `)` a `->` follows, starts the parameters of a function type.
    pub(super) fn is_function_type(&self, open: usize) -> bool {
        let leaves = &self.leaves;
        if self.modifiers_before(open).is_some() {
            return true;
        }
        let Some(before) = leaves.prev_code(open) else {
            return false;
        };
        match leaves.text(before) {
            ":" | "<" | "." | "?." | "is" | "as" | "->" | "in" | "out" | "(" | "?" | "&" | "="
            | "suspend" => true,
            "," => {
                let is_in_brackets = leaves
                    .outer(open)
                    .is_some_and(|outer| leaves.is_text(outer, "("));
                is_in_brackets || is_in_type_arguments(leaves, before)
            }
            _ => false,
        }
    }
}

/// Whether the leaf before a `{` makes it the body of a `when`.
fn is_when_header(leaves: &Leaves, before: usize) -> bool {
    let subject = leaves
        .partner(before)
        .filter(|_| leaves.is_text(before, ")"))
        .and_then(|open| leaves.prev_code(open));
    leaves.is_text(subject.unwrap_or(before), "when")
}

fn read_lambda_param(leaves: &Leaves, cursor: usize) -> Option<Param> {
    let mut end = if leaves.is_text(cursor, "(") {
        leaves.partner(cursor)? + 1
    } else {
        leaves.is_word(cursor).then_some(cursor + 1)?
    };
    let mut param = Param {
        modifiers: cursor..cursor,
        name: leaves.is_word(cursor).then_some(cursor),
        ..Param::default()
    };
    let colon = leaves.code_at(end);
    if leaves.is_text(colon, ":") {
        let start = leaves.next_code(colon);
        end = leaves.type_end(start)?;
        param.colon = Some(colon);
        param.of_type = Some(start..end);
    }
    param.range = cursor..end;
    Some(param)
}

/// Whether the `,` at `comma` separates type arguments: a `<` opens before it, with only types in between.
fn is_in_type_arguments(leaves: &Leaves, comma: usize) -> bool {
    let mut depth = 0_usize;
    let mut cursor = comma;
    while let Some(before) = leaves.prev_code(cursor) {
        cursor = before;
        match leaves.text(before) {
            ">" => depth += 1,
            "<" if depth == 0 => return true,
            "<" => depth -= 1,
            ")" => {
                let Some(open) = leaves.partner(before) else {
                    return false;
                };
                cursor = open;
            }
            "," | "." | "?" | "*" | "->" | "&" | "?." => {}
            _ if leaves.is_word(before) => {}
            _ => return false,
        }
    }
    false
}
