//! Types, their parameters and arguments.

use super::super::build::Binding;
use super::{Kind, Parser};

impl Parser<'_> {
    pub(super) fn type_reference(&mut self) {
        let mark = self.mark();
        self.type_contents(true);
        self.done(mark, Kind::TypeReference);
    }

    /// A type after `as` or `is`, where `&` is not part of it.
    pub(super) fn type_operand(&mut self) {
        let mark = self.mark();
        self.type_contents(false);
        self.done(mark, Kind::TypeReference);
    }

    fn type_contents(&mut self, can_intersect: bool) {
        self.type_modifiers();
        let mark = self.mark();
        let mut is_function = false;
        match self.current() {
            Kind::Identifier => self.user_type(),
            Kind::LPar => is_function = self.parenthesized_type(),
            _ => self.fail(),
        }
        self.nullable_suffix(mark);
        if can_intersect && self.is_at(Kind::And) {
            self.done(mark, Kind::TypeReference);
            self.bump();
            self.type_reference();
            self.done(mark, Kind::IntersectionType);
            return;
        }
        if self.is_at(Kind::Dot) && !is_function {
            self.done(mark, Kind::TypeReference);
            self.done(mark, Kind::FunctionTypeReceiver);
            self.bump();
            self.function_type(mark);
        }
    }

    fn type_modifiers(&mut self) {
        let mark = self.mark();
        loop {
            if self.is_at(Kind::AtSign) {
                self.annotation_or_list(true);
            } else if self.is_at_word("suspend") && self.ahead(1) != Kind::Eof {
                self.bump_as(Kind::Modifier);
            } else {
                break;
            }
        }
        self.done(mark, Kind::ModifierList);
    }

    /// `(Type)`, or a function type; whether it was one.
    fn parenthesized_type(&mut self) -> bool {
        let mark = self.mark();
        let start = self.checkpoint();
        self.bump();
        self.type_contents(true);
        if self.is_at(Kind::RPar) && self.ahead(1) != Kind::Arrow {
            self.bump();
            return false;
        }
        self.restore(&start);
        self.function_type(mark);
        true
    }

    fn function_type(&mut self, mark: usize) {
        self.parameter_list(Self::function_type_parameter);
        self.expect(Kind::Arrow);
        self.type_reference();
        self.done(mark, Kind::FunctionType);
    }

    fn function_type_parameter(&mut self) {
        let start = self.checkpoint();
        self.modifier_list(&[Kind::Comma, Kind::Colon, Kind::Assign, Kind::RPar]);
        let is_named = self.is_at(Kind::Identifier) && self.ahead(1) == Kind::Colon;
        self.restore(&start);
        if is_named {
            self.value_parameter();
            return;
        }
        let mark = self.mark();
        self.type_reference();
        self.done_bound(mark, Kind::ValueParameter, Binding::Documented);
    }

    fn nullable_suffix(&mut self, mark: usize) {
        loop {
            match self.current() {
                Kind::Quest => self.bump(),
                // `Type?.name`, where a dot follows the nullable type
                Kind::SafeAccess => self.bump_half(Kind::Quest),
                _ => return,
            }
            self.done(mark, Kind::NullableType);
        }
    }

    pub(super) fn user_type(&mut self) {
        let mark = self.mark();
        loop {
            self.reference();
            if self.is_at(Kind::OpenAngle) && !self.type_arguments() {
                self.fail();
            }
            self.done(mark, Kind::UserType);
            if !self.is_at(Kind::Dot) || self.ahead(1) == Kind::LPar {
                return;
            }
            self.bump();
        }
    }

    /// `<A, out B>`; `false` when the text is something else (then nothing may be kept of it).
    pub(super) fn type_arguments(&mut self) -> bool {
        let mark = self.mark();
        self.newlines.push(false);
        self.bump();
        while !self.has_failed {
            let projection = self.mark();
            self.projection_modifiers();
            if !self.accept(Kind::Mul) {
                self.type_reference();
            }
            self.done(projection, Kind::TypeProjection);
            if !self.accept(Kind::Comma) || self.is_at(Kind::CloseAngle) {
                break;
            }
        }
        let is_closed = self.accept(Kind::CloseAngle);
        self.newlines.pop();
        self.done(mark, Kind::TypeArgumentList);
        is_closed && !self.has_failed
    }

    fn projection_modifiers(&mut self) {
        let mark = self.mark();
        loop {
            let is_variance = self.is_at(Kind::InKeyword) || self.is_at_word("out");
            let is_name = matches!(self.ahead(1), Kind::Comma | Kind::Colon | Kind::CloseAngle);
            if !is_variance || is_name {
                break;
            }
            self.bump_as(Kind::Modifier);
        }
        self.done(mark, Kind::ModifierList);
    }

    pub(super) fn type_parameters(&mut self) {
        if !self.is_at(Kind::OpenAngle) {
            return;
        }
        let mark = self.mark();
        self.newlines.push(false);
        self.bump();
        while !self.has_failed {
            let parameter = self.mark();
            self.modifier_list(&[Kind::Comma, Kind::Colon, Kind::CloseAngle]);
            self.expect(Kind::Identifier);
            if self.accept(Kind::Colon) {
                self.type_reference();
            }
            self.done(parameter, Kind::TypeParameter);
            if !self.accept(Kind::Comma) || self.is_at(Kind::CloseAngle) {
                break;
            }
        }
        self.expect(Kind::CloseAngle);
        self.newlines.pop();
        self.done(mark, Kind::TypeParameterList);
    }

    pub(super) fn type_constraints(&mut self) {
        if !self.is_at_word("where") {
            return;
        }
        self.bump_as(Kind::SoftKeyword);
        let mark = self.mark();
        loop {
            let constraint = self.mark();
            self.annotations();
            self.reference();
            self.expect(Kind::Colon);
            self.type_reference();
            self.done(constraint, Kind::TypeConstraint);
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.done(mark, Kind::TypeConstraintList);
    }
}
