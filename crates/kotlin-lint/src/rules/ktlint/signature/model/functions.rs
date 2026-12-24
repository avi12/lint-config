//! Reads the headers of functions and properties.

use std::ops::Range;

use super::Model;
use super::binding::{self, Above};
use super::leaves::Leaves;
use super::params::{Owner, ParamList};
use crate::source::SourceFile;

/// What a function does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Body {
    /// `{ }`, at this `{`.
    Block(usize),
    /// `= expression`, at this `=`.
    Expression(usize),
    /// Nothing: it is abstract.
    None,
}

/// A function, named or not.
#[derive(Clone, Debug)]
pub(in super::super) struct Function {
    /// The leaves it covers, the comments that belong to it included.
    pub(in super::super) range: Range<usize>,
    /// Its `fun`.
    pub(in super::super) keyword: usize,
    /// Its parameters.
    pub(in super::super) list: ParamList,
    /// The leaves of its return type.
    pub(in super::super) returns: Option<Range<usize>>,
    /// Its body.
    pub(in super::super) body: Body,
}

/// A property, of a class, a file or a block.
#[derive(Clone, Debug)]
pub(in super::super) struct Property {
    /// Its first leaf, the comments that belong to it included.
    pub(in super::super) start: usize,
    /// Its name.
    pub(in super::super) name: usize,
    /// The `:` before its type.
    pub(in super::super) colon: Option<usize>,
    /// The leaves of the first type in it: its receiver's, or else its own.
    pub(in super::super) first_type: Option<Range<usize>>,
    /// The `=` before its value.
    pub(in super::super) equals: Option<usize>,
    /// Where its value starts.
    pub(in super::super) value: Option<usize>,
}

/// The kinds of node that end where a function ends.
const FUNCTION_NODES: [&str; 2] = ["function_declaration", "anonymous_function"];

/// Leaves after which the name of a property is not read to its end.
const NAME_JOINTS: [&str; 4] = [".", "?.", "<", "?"];

impl Model {
    /// The function whose `fun` is at `keyword`.
    pub(super) fn read_function(&self, file: &SourceFile, keyword: usize) -> Option<Function> {
        let leaves = &self.leaves;
        let open = parameters_open(leaves, keyword)?;
        let list = self.read_params(open, Owner::Declaration)?;
        let mut end = list.range.end;
        let mut returns = None;
        let colon = leaves.code_at(end);
        if leaves.is_text(colon, ":") {
            let start = leaves.next_code(colon);
            end = leaves.type_end(start)?;
            returns = Some(start..end);
        }
        end = constraints_end(leaves, end);
        let next = leaves.code_at(end);
        let (body, body_end) = match leaves.text(next) {
            "{" => (Body::Block(next), leaves.partner(next)? + 1),
            "=" => (
                Body::Expression(next),
                expression_body_end(leaves, file, next),
            ),
            _ => (Body::None, end),
        };
        let start = binding::start_of(leaves, self.first_code_of(keyword), Above::Any);
        Some(Function {
            range: start..binding::end_of(leaves, body_end),
            keyword,
            list,
            returns,
            body,
        })
    }

    /// The first code leaf of the declaration at `keyword`: its first modifier, or the keyword.
    pub(super) fn first_code_of(&self, keyword: usize) -> usize {
        self.modifiers_before(keyword)
            .map_or(keyword, |modifiers| modifiers.start)
    }

    /// The first leaf of the property at `keyword`: a local one takes no plain comment above it.
    fn property_start(&self, keyword: usize) -> usize {
        let is_member = self.leaves.outer(keyword).is_none_or(|outer| {
            let mut bodies = self.bodies.iter().rev();
            bodies.any(|body| body.open == outer)
        });
        let above = if is_member { Above::Any } else { Above::Doc };
        binding::start_of(&self.leaves, self.first_code_of(keyword), above)
    }

    /// The property whose `val` or `var` is at `keyword`; `None` for a destructuring declaration.
    pub(super) fn read_property(&self, keyword: usize) -> Option<Property> {
        let leaves = &self.leaves;
        let mut cursor = leaves.next_code(keyword);
        if leaves.is_text(cursor, "<") {
            cursor = leaves.code_at(leaves.type_parameters_end(cursor)?);
        }
        let header = cursor;
        let (name, dot) = read_property_name(leaves, header)?;
        let mut property = Property {
            start: self.property_start(keyword),
            name,
            colon: None,
            first_type: dot.map(|dot| header..leaves.prev_code(dot).map_or(dot, |last| last + 1)),
            equals: None,
            value: None,
        };
        cursor = leaves.next_code(name);
        if leaves.is_text(cursor, ":") {
            let start = leaves.next_code(cursor);
            let end = leaves.type_end(start)?;
            property.colon = Some(cursor);
            property.first_type = property.first_type.or(Some(start..end));
            cursor = leaves.code_at(constraints_end(leaves, end));
        }
        if leaves.is_text(cursor, "=") {
            property.equals = Some(cursor);
            property.value = Some(leaves.next_code(cursor));
        }
        Some(property)
    }
}

/// The name of the property whose receiver or name starts at `index`, and the last dot before it.
fn read_property_name(leaves: &Leaves, index: usize) -> Option<(usize, Option<usize>)> {
    let mut cursor = index;
    let mut dot = None;
    loop {
        if leaves.is_word(cursor) {
            let next = leaves.next_code(cursor);
            if !NAME_JOINTS.iter().any(|mark| leaves.is_text(next, mark)) {
                return Some((cursor, dot));
            }
            cursor = next;
            continue;
        }
        cursor = match leaves.text(cursor) {
            "." | "?." => {
                dot = Some(cursor);
                leaves.next_code(cursor)
            }
            "?" => leaves.next_code(cursor),
            "(" => leaves.next_code(leaves.partner(cursor)?),
            "<" => leaves.code_at(leaves.type_arguments_end(cursor)?),
            "@" => leaves.code_at(leaves.annotation_end(cursor)),
            _ => return None,
        };
    }
}

/// The `(` of the parameters of the function at `keyword`, past its type parameters, receiver and name.
fn parameters_open(leaves: &Leaves, keyword: usize) -> Option<usize> {
    let mut cursor = leaves.next_code(keyword);
    if leaves.is_text(cursor, "<") {
        cursor = leaves.code_at(leaves.type_parameters_end(cursor)?);
    }
    loop {
        cursor = match leaves.text(cursor) {
            "(" => {
                let after = leaves.next_code(leaves.partner(cursor)?);
                let is_receiver = [".", "?.", "?"]
                    .iter()
                    .any(|mark| leaves.is_text(after, mark));
                if !is_receiver {
                    return Some(cursor);
                }
                after
            }
            "<" => leaves.code_at(leaves.type_arguments_end(cursor)?),
            "@" => leaves.code_at(leaves.annotation_end(cursor)),
            "." | "?." | "?" => leaves.next_code(cursor),
            "interface" => return None,
            _ if leaves.is_word(cursor) => leaves.next_code(cursor),
            _ => return None,
        };
    }
}

/// The index after the `where` constraints that follow `end`, or `end` when none do.
pub(super) fn constraints_end(leaves: &Leaves, end: usize) -> usize {
    let mut cursor = leaves.code_at(end);
    if !leaves.is_text(cursor, "where") {
        return end;
    }
    loop {
        cursor = leaves.next_code(cursor);
        while leaves.is_annotation(cursor) {
            cursor = leaves.code_at(leaves.annotation_end(cursor));
        }
        let colon = leaves.next_code(cursor);
        let bound = leaves.type_end(leaves.next_code(colon));
        let (true, Some(after)) = (leaves.is_text(colon, ":"), bound) else {
            return cursor;
        };
        cursor = leaves.code_at(after);
        if !leaves.is_text(cursor, ",") {
            return after;
        }
    }
}

/// The index after the expression that follows the `=` at `equals`: the parser knows where it ends, unless it could
/// not read the function.
fn expression_body_end(leaves: &Leaves, file: &SourceFile, equals: usize) -> usize {
    let offset = leaves.offset(equals);
    let mut node = file.root().descendant_for_byte_range(offset, offset + 1);
    while let Some(found) = node.filter(|found| !FUNCTION_NODES.contains(&found.kind())) {
        node = found.parent();
    }
    let known = node
        .filter(|found| !found.has_error())
        .map(|found| leaves.index_at(found.end_byte()));
    let end = known.unwrap_or_else(|| leaves.statement_end(leaves.next_code(equals)));
    leaves.prev_code(end).map_or(end, |last| last + 1)
}
