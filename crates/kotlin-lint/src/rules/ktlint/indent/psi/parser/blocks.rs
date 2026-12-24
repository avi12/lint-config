//! Statements, blocks and lambdas.

use super::super::kind::Kind;
use super::classes::Place;
use super::modifiers::Modifiers;
use super::{Binding, Parser};

/// What braces are where a lambda and a block look alike.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Braces {
    /// Always a lambda.
    Lambda,
    /// A block, unless they have parameters: the body of an `if`.
    PreferBlock,
}

impl Parser<'_> {
    /// `{ statements }`.
    pub(super) fn block(&mut self) {
        let mark = self.mark();
        self.bracketed(true, |parser| {
            parser.expect(Kind::LeftBrace);
            parser.statements(Place::Local);
            parser.expect(Kind::RightBrace);
        });
        self.close(mark, Kind::Block);
    }

    pub(super) fn statements(&mut self, place: Place) {
        while self.eat(Kind::Semicolon) {}
        while !self.is_end() && !self.is_at(Kind::RightBrace) {
            if !self.kind().starts_statement() {
                self.fail();
                return;
            }
            if !self.local_declaration(false, place) {
                self.block_level_expression();
            }
            // A script does not ask for a line break between its statements
            let is_ended =
                place == Place::Script || self.is_statement_end() || self.is_at(Kind::RightBrace);
            if !is_ended {
                self.fail();
            }
            while self.eat(Kind::Semicolon) {}
        }
    }

    /// Takes the declaration here, if there is one; with `is_expression` only one that is a value: `fun() { }`.
    pub(super) fn local_declaration(&mut self, is_expression: bool, place: Place) -> bool {
        let mark = self.mark();
        let modifiers = self.declaration_modifiers();
        let kind = if is_expression {
            let is_function = self.is_at(Kind::FunWord) && self.function(true);
            is_function.then_some(Kind::Fun)
        } else {
            self.named_declaration(modifiers, place)
        };
        let Some(kind) = kind else {
            self.undo(mark);
            return false;
        };
        let binding = if matches!(kind, Kind::Property | Kind::Destructuring) {
            Binding::Documented
        } else {
            Binding::Commented
        };
        self.close_bound(mark, kind, binding);
        true
    }

    /// The declaration here, unless it is an `object : Type { }` used as a value.
    fn named_declaration(&mut self, modifiers: Modifiers, place: Place) -> Option<Kind> {
        let is_object_literal =
            self.is_at(Kind::ObjectWord) && matches!(self.ahead(1), Kind::Colon | Kind::LeftBrace);
        if is_object_literal {
            return None;
        }
        self.declaration(modifiers, place)
    }

    fn block_level_expression(&mut self) {
        if !self.is_at(Kind::AtSign) {
            self.expression();
            return;
        }
        let mark = self.mark();
        self.annotations();
        if !self.is_after_break() {
            self.undo(mark);
            self.expression();
            return;
        }
        self.block_level_expression();
        self.close(mark, Kind::AnnotatedExpression);
    }

    /// The body of an `if`, a loop or a branch of `when`.
    pub(super) fn control_body(&mut self) {
        if !self.annotated_lambda(Braces::PreferBlock) {
            self.block_level_expression();
        }
    }

    /// Takes `@A label@ { }`, if that is what is here.
    pub(super) fn annotated_lambda(&mut self, braces: Braces) -> bool {
        let is_possible = matches!(self.kind(), Kind::AtSign | Kind::LeftBrace) || self.is_label();
        if !is_possible {
            return false;
        }
        let annotated = self.mark();
        let has_annotations = self.annotations();
        let labeled = self.mark();
        let has_label = self.is_label();
        if has_label {
            self.label();
        }
        if !self.is_at(Kind::LeftBrace) {
            self.undo(annotated);
            return false;
        }
        self.function_literal(braces);
        if has_label {
            self.close(labeled, Kind::Element);
        }
        if has_annotations {
            self.close(annotated, Kind::AnnotatedExpression);
        }
        true
    }

    pub(super) fn function_literal(&mut self, braces: Braces) {
        self.nested(|parser| {
            parser.bracketed(true, |parser| parser.function_literal_parts(braces));
        });
    }

    fn function_literal_parts(&mut self, braces: Braces) {
        let literal = self.mark();
        self.advance();
        let has_parameters = self.lambda_parameters();
        if !has_parameters && braces == Braces::PreferBlock {
            self.statements(Place::Local);
            self.expect(Kind::RightBrace);
            self.close(literal, Kind::Block);
            return;
        }
        let body = self.mark();
        self.statements(Place::Local);
        self.close_bound(body, Kind::Block, Binding::Filled);
        self.expect(Kind::RightBrace);
        self.close(literal, Kind::FunctionLiteral);
        self.close(literal, Kind::Element);
    }

    /// Takes `a, (b, c) ->`, if the braces start with it.
    fn lambda_parameters(&mut self) -> bool {
        let list = self.mark();
        while matches!(self.kind(), Kind::Name | Kind::LeftParen) {
            let mark = self.mark();
            if self.is_at(Kind::LeftParen) {
                self.destructured_names();
                self.close(mark, Kind::Destructuring);
            } else {
                self.advance();
            }
            if self.eat(Kind::Colon) {
                self.type_reference();
            }
            self.close(mark, Kind::ValueParameter);
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        if !self.is_at(Kind::Arrow) {
            self.undo(list);
            return false;
        }
        self.close(list, Kind::ValueParameterList);
        self.advance();
        true
    }
}
