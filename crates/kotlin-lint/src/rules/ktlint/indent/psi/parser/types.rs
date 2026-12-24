//! Types, type parameters and type arguments.

use super::super::kind::Kind;
use super::modifiers::{AnnotationPlace, Words};
use super::{Mark, Parser};

impl Parser<'_> {
    pub(super) fn type_reference(&mut self) {
        self.type_reference_with(true);
    }

    /// A type; without `can_intersect`, `A & B` ends after `A`.
    pub(super) fn type_reference_with(&mut self, can_intersect: bool) {
        let mark = self.mark();
        self.nested(|parser| parser.type_contents(can_intersect));
        self.close(mark, Kind::TypeReference);
    }

    fn type_contents(&mut self, can_intersect: bool) {
        self.modifiers(Words::Type, AnnotationPlace::Type, &[]);
        let start = self.mark();
        if self.at_word("context") && self.ahead(1) == Kind::LeftParen {
            self.context_receivers(true);
        }
        let element = self.mark();
        let mut is_function = false;
        if self.is_at(Kind::Name) {
            self.user_type();
        } else if self.is_at(Kind::LeftParen) {
            is_function = self.parenthesized_type(start);
        } else {
            self.fail();
        }
        self.unjoined(|parser| parser.nullable_suffix(element));
        if can_intersect && self.is_at(Kind::And) {
            self.close(element, Kind::TypeReference);
            self.advance();
            self.type_reference();
            self.close(element, Kind::Element);
            return;
        }
        if self.is_at(Kind::Dot) && !is_function {
            self.close(element, Kind::TypeReference);
            self.close(element, Kind::Element);
            self.advance();
            self.function_type(start);
        }
    }

    /// `(A)`, or a function type from `start` on: whether it is the latter.
    fn parenthesized_type(&mut self, start: Mark) -> bool {
        if self.is_function_type() {
            self.function_type(start);
            return true;
        }
        self.advance();
        self.nested(|parser| parser.type_contents(true));
        self.expect(Kind::RightParen);
        false
    }

    /// Whether an arrow follows the `)` that closes the `(` here.
    fn is_function_type(&self) -> bool {
        let mut depth = 0_usize;
        for index in self.position..self.limit {
            match self.kind_at(index) {
                Kind::LeftParen => depth += 1,
                Kind::RightParen if depth == 1 => return self.kind_at(index + 1) == Kind::Arrow,
                Kind::RightParen => depth -= 1,
                _ => {}
            }
        }
        false
    }

    fn function_type(&mut self, start: Mark) {
        self.value_parameters(true, true);
        self.expect(Kind::Arrow);
        self.type_reference();
        self.close(start, Kind::Element);
    }

    fn nullable_suffix(&mut self, element: Mark) {
        while self.is_at(Kind::Quest) {
            let is_elvis = self.ahead(1) == Kind::Colon && self.is_touching(self.position + 1);
            if is_elvis {
                return;
            }
            self.advance();
            self.close(element, Kind::NullableType);
        }
    }

    pub(super) fn user_type(&mut self) {
        let mark = self.mark();
        loop {
            let name = self.mark();
            self.expect(Kind::Name);
            self.close(name, Kind::Element);
            self.type_arguments();
            let is_qualified = self.is_at(Kind::Dot) && self.ahead(1) != Kind::LeftParen;
            self.close(mark, Kind::UserType);
            if !is_qualified {
                return;
            }
            self.advance();
        }
    }

    /// The `<A, B>` here, if there is one.
    fn type_arguments(&mut self) {
        if self.is_at(Kind::LessThan) {
            let mark = self.mark();
            self.bracketed(false, Self::type_argument_loop);
            self.close(mark, Kind::TypeArgumentList);
        }
    }

    /// Takes the `<A, B>` here if it is one and not a comparison.
    pub(super) fn try_type_arguments(&mut self) -> bool {
        let mark = self.mark();
        self.type_arguments();
        if self.has_failed {
            self.undo(mark);
            return false;
        }
        true
    }

    fn type_argument_loop(&mut self) {
        self.advance();
        loop {
            let mark = self.mark();
            self.modifiers(
                Words::TypeArgument,
                AnnotationPlace::Nowhere,
                &[Kind::Comma, Kind::Colon, Kind::GreaterThan],
            );
            if !self.eat(Kind::Star) {
                self.type_reference();
            }
            self.close(mark, Kind::Element);
            if !self.eat(Kind::Comma) || self.is_at(Kind::GreaterThan) {
                break;
            }
        }
        self.expect(Kind::GreaterThan);
    }

    /// The `<T : Bound>` of a declaration, if there is one.
    pub(super) fn type_parameters(&mut self) {
        if !self.is_at(Kind::LessThan) {
            return;
        }
        let list = self.mark();
        self.bracketed(false, Self::type_parameter_loop);
        self.close(list, Kind::TypeParameterList);
    }

    fn type_parameter_loop(&mut self) {
        self.advance();
        loop {
            let mark = self.mark();
            self.modifiers(
                Words::Declaration,
                AnnotationPlace::Declaration,
                &[Kind::GreaterThan, Kind::Comma, Kind::Colon],
            );
            self.expect(Kind::Name);
            if self.eat(Kind::Colon) {
                self.type_reference();
            }
            self.close(mark, Kind::Element);
            if !self.eat(Kind::Comma) || self.is_at(Kind::GreaterThan) {
                break;
            }
        }
        self.expect(Kind::GreaterThan);
    }

    /// The `where T : Bound, …` of a declaration, if there is one.
    pub(super) fn type_constraints(&mut self) {
        if !self.at_word("where") {
            return;
        }
        self.advance_as(Kind::WhereWord);
        let list = self.mark();
        loop {
            let mark = self.mark();
            self.annotations();
            let name = self.mark();
            self.expect(Kind::Name);
            self.close(name, Kind::Element);
            self.expect(Kind::Colon);
            self.type_reference();
            self.close(mark, Kind::Element);
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.close(list, Kind::TypeConstraintList);
    }
}
