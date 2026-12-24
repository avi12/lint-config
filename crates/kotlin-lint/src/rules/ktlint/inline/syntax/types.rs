//! Finds where a type ends.

use super::outline::Outline;
use super::token::Kind;

impl Outline {
    /// The token after the annotations (and `suspend`) that start a type at `i`.
    pub(super) fn skip_type_modifiers(&self, mut i: usize) -> usize {
        loop {
            let next = self.next_code(i);
            if self.symbol(i) == "@" {
                i = self.skip_annotation(i, false);
                continue;
            }
            let goes_on = matches!(self.symbol(next), "(" | "@") || self.kind(next) == Kind::Word;
            if self.word(i) == "suspend" && goes_on {
                i = next;
                continue;
            }
            return i;
        }
    }

    /// The token after the annotation whose `@` is `i`; `is_loose` lets a space stand before its arguments.
    pub(in crate::rules::ktlint::inline) fn skip_annotation(
        &self,
        i: usize,
        is_loose: bool,
    ) -> usize {
        let mut next = self.next_code(i);
        if self.symbol(self.next_code(next)) == ":" && self.kind(next) == Kind::Word {
            next = self.next_code(self.next_code(next));
        }
        if self.symbol(next) == "[" && self.partner(next) != 0 {
            return self.next_code(self.partner(next));
        }
        let mut last = next;
        while self.symbol(self.next_code(last)) == "." {
            last = self.next_code(self.next_code(last));
        }
        let mut after = self.next_code(last);
        if self.symbol(after) == "<" && self.partner(after) != 0 {
            last = self.partner(after);
            after = self.next_code(last);
        }
        let is_adjacent = after == last + 1 || (is_loose && !self.has_newline_between(last, after));
        let close = self.partner(after);
        let is_function_type = self.symbol(self.next_code(close)) == "->";
        if self.symbol(after) == "(" && is_adjacent && close != 0 && !is_function_type {
            return self.next_code(close);
        }
        after
    }

    /// The last token of the type that starts at `i`, or the token before `i` when none does.
    pub(super) fn type_end(&self, i: usize) -> usize {
        let mut next = self.skip_type_modifiers(i);
        let mut last = i.saturating_sub(1);
        loop {
            let close = self.partner(next);
            match (self.kind(next), self.symbol(next)) {
                (Kind::Word, _) => last = next,
                (_, "(") if close != 0 => last = close,
                _ => return last,
            }
            let mut after = self.next_code(last);
            if self.symbol(after) == "<" && self.partner(after) != 0 {
                last = self.partner(after);
                after = self.next_code(last);
            }
            while self.symbol(after) == "?" {
                last = after;
                after = self.next_code(last);
            }
            let is_function_type = self.symbol(after) == "->" && self.symbol(last) == ")";
            if !is_function_type && !matches!(self.symbol(after), "." | "?." | "&") {
                return last;
            }
            next = self.skip_type_modifiers(self.next_code(after));
        }
    }
}
