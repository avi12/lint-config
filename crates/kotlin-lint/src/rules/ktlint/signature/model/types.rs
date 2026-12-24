//! Walks over types, type arguments and expressions without building anything.

use super::leaves::{Kind, Leaves};

/// Operators that go on with the expression of the line above.
const NEWLINE_OPERATORS: [&str; 7] = [".", "?.", ":", "as", "?:", "&&", "||"];

/// Leaves that ask for an operand.
pub(super) const OPERAND_SEEKERS: [&str; 29] = [
    "=", "+", "-", "*", "/", "%", ".", "?.", "::", "?:", "&&", "||", "==", "!=", "===", "!==",
    "<=", ">=", "+=", "-=", "*=", "/=", "!", "..", "..<", "in", "is", "as", "else",
];

/// Leaves that close whatever expression stands before them.
const CLOSERS: [&str; 5] = [")", "]", "}", ",", ";"];

impl Leaves {
    /// The index after the annotation whose `@` is at `index`.
    pub(in super::super) fn annotation_end(&self, index: usize) -> usize {
        let mut cursor = index + 1;
        let is_targeted = self.is_word(cursor) && self.is_text(cursor + 1, ":");
        if is_targeted {
            cursor += 2;
        }
        if self.is_text(cursor, "[") {
            return self.partner(cursor).unwrap_or(cursor) + 1;
        }
        while self.is_word(cursor) && self.is_text(cursor + 1, ".") {
            cursor += 2;
        }
        cursor += 1;
        if self.is_text(cursor, "<") {
            cursor = self.type_arguments_end(cursor).unwrap_or(cursor);
        }
        if self.is_text(cursor, "(") {
            return self.partner(cursor).unwrap_or(cursor) + 1;
        }
        cursor
    }

    /// The index after the type that starts at the code leaf `index`; `None` when none does.
    pub(in super::super) fn type_end(&self, index: usize) -> Option<usize> {
        let mut cursor = self.type_start(index);
        if self.is_text(cursor, "(") {
            let close = self.partner(cursor)?;
            let arrow = self.next_code(close);
            if self.is_text(arrow, "->") {
                return self.type_end(self.next_code(arrow));
            }
            cursor = close + 1;
        } else {
            cursor = self.user_type_end(cursor)?;
        }
        while self.is_text(self.code_at(cursor), "?") {
            cursor = self.code_at(cursor) + 1;
        }
        let next = self.code_at(cursor);
        if self.is_text(next, "&") {
            return self.type_end(self.next_code(next));
        }
        let has_dot = self.is_text(next, ".") || self.is_text(next, "?.");
        let open = self.next_code(next);
        if !has_dot || !self.is_text(open, "(") {
            return Some(cursor);
        }
        let arrow = self.next_code(self.partner(open)?);
        if !self.is_text(arrow, "->") {
            return Some(cursor);
        }
        self.type_end(self.next_code(arrow))
    }

    /// Skips the annotations, `suspend` and context a type may start with.
    fn type_start(&self, index: usize) -> usize {
        let mut cursor = index;
        loop {
            let next = self.next_code(cursor);
            if self.is_annotation(cursor) {
                cursor = self.code_at(self.annotation_end(cursor));
            } else if self.is_text(cursor, "suspend") {
                cursor = next;
            } else if self.is_text(cursor, "context") && self.is_text(next, "(") {
                cursor = self.next_code(self.partner(next).unwrap_or(next));
            } else {
                return cursor;
            }
        }
    }

    fn user_type_end(&self, index: usize) -> Option<usize> {
        let mut cursor = index;
        loop {
            if !self.is_word(cursor) {
                return None;
            }
            let mut end = cursor + 1;
            let open = self.code_at(end);
            if self.is_text(open, "<") {
                end = self.type_arguments_end(open)?;
            }
            let dot = self.code_at(end);
            let is_qualified = self.is_text(dot, ".") && self.is_word(self.next_code(dot));
            if !is_qualified {
                return Some(end);
            }
            cursor = self.next_code(dot);
        }
    }

    /// The index after the `>` that closes the type arguments opened at `index`; `None` when they do not read as such.
    pub(in super::super) fn type_arguments_end(&self, index: usize) -> Option<usize> {
        let mut cursor = self.next_code(index);
        loop {
            if self.is_text(cursor, ">") {
                return Some(cursor + 1);
            }
            cursor = self.code_at(self.projection_end(cursor)?);
            if self.is_text(cursor, ",") {
                cursor = self.next_code(cursor);
            } else if !self.is_text(cursor, ">") {
                return None;
            }
        }
    }

    /// The index after one type argument: `*`, or a type with `in` or `out` before it.
    pub(in super::super) fn projection_end(&self, index: usize) -> Option<usize> {
        if self.is_text(index, "*") {
            return Some(index + 1);
        }
        self.type_end(self.projection_type(index))
    }

    /// Where the type of a type argument starts, after its `in` or `out`.
    pub(in super::super) fn projection_type(&self, index: usize) -> usize {
        let next = self.next_code(index);
        let can_vary = self.is_text(index, "in") || self.is_text(index, "out");
        let is_before_type = self.is_word(next) || self.is_text(next, "(");
        if can_vary && is_before_type {
            next
        } else {
            index
        }
    }

    /// The index after the `>` of the type parameters opened at `index`.
    pub(in super::super) fn type_parameters_end(&self, index: usize) -> Option<usize> {
        let mut depth = 0_usize;
        let mut cursor = index;
        while cursor < self.len() {
            match self.text(cursor) {
                "<" => depth += 1,
                ">" => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        return Some(cursor + 1);
                    }
                }
                "(" => cursor = self.partner(cursor)?,
                "{" | ")" => return None,
                _ => {}
            }
            cursor += 1;
        }
        None
    }

    /// The index of the `,` that ends the expression at `index`, or `limit`.
    pub(super) fn expression_end(&self, index: usize, limit: usize) -> usize {
        let mut cursor = index;
        while cursor < limit {
            if self.is_text(cursor, ",") {
                return cursor;
            }
            cursor = self.after_group(cursor);
        }
        limit
    }

    /// The index after the leaf, or after the whole group it opens.
    pub(super) fn after_group(&self, index: usize) -> usize {
        if self.is_text(index, "<") {
            return self.call_type_arguments_end(index).unwrap_or(index + 1);
        }
        self.partner(index)
            .filter(|&close| close > index)
            .map_or(index + 1, |close| close + 1)
    }

    /// As [`Self::type_arguments_end`], for a `<` in an expression, where what surrounds it decides what it is.
    pub(in super::super) fn call_type_arguments_end(&self, index: usize) -> Option<usize> {
        let is_after_name = index
            .checked_sub(1)
            .is_some_and(|before| self.is_word(before));
        if !is_after_name {
            return None;
        }
        let end = self.type_arguments_end(index)?;
        let next = self.code_at(end);
        let is_operand = matches!(self.kind(next), Some(Kind::Word | Kind::Literal));
        let is_comparison = is_operand && !self.spans_lines(end, next);
        (!is_comparison).then_some(end)
    }

    /// Whether the code leaf at `index` starts something new rather than going on with the expression before it.
    pub(in super::super) fn is_after_expression(&self, index: usize) -> bool {
        let is_closed = index >= self.len() || CLOSERS.iter().any(|mark| self.is_text(index, mark));
        if is_closed {
            return true;
        }
        let Some(before) = self.prev_code(index) else {
            return true;
        };
        let goes_on = NEWLINE_OPERATORS
            .iter()
            .any(|mark| self.is_text(index, mark))
            || OPERAND_SEEKERS
                .iter()
                .any(|mark| self.is_text(before, mark));
        self.spans_lines(before + 1, index) && !goes_on
    }

    /// The first code leaf after the expression at `start`, judged by its line breaks.
    pub(in super::super) fn statement_end(&self, start: usize) -> usize {
        let mut cursor = start;
        while cursor < self.len() {
            cursor = self.code_at(self.after_group(cursor));
            if self.is_after_expression(cursor) {
                break;
            }
        }
        cursor
    }
}
