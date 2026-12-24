//! `if`, `when`, `try`, loops and jumps.

use super::super::kind::Kind;
use super::modifiers::{AnnotationPlace, Words};
use super::{Binding, Parser};

impl Parser<'_> {
    /// An expression that starts with a keyword of its own.
    pub(super) fn control(&mut self) {
        let mark = self.mark();
        let word = self.kind();
        self.advance();
        let kind = match word {
            Kind::IfWord => {
                self.if_parts();
                Kind::IfExpression
            }
            Kind::WhenWord => {
                self.when_parts();
                Kind::When
            }
            Kind::TryWord => {
                self.try_parts();
                Kind::Try
            }
            Kind::ForWord => {
                self.for_parts();
                Kind::For
            }
            Kind::WhileWord => {
                self.condition();
                self.loop_body();
                Kind::While
            }
            _ => {
                self.jump_parts(word);
                Kind::Element
            }
        };
        self.close(mark, kind);
    }

    fn jump_parts(&mut self, word: Kind) {
        match word {
            Kind::DoWord => {
                if !self.is_at(Kind::WhileWord) {
                    self.loop_body();
                }
                self.expect(Kind::WhileWord);
                self.condition();
            }
            Kind::ReturnWord => {
                self.label_reference();
                if self.kind().starts_expression() && !self.is_statement_end() {
                    self.expression();
                }
            }
            Kind::BreakWord | Kind::ContinueWord => self.label_reference(),
            Kind::ThrowWord => self.expression(),
            _ => self.fail(),
        }
    }

    fn condition(&mut self) {
        self.bracketed(false, |parser| {
            parser.expect(Kind::LeftParen);
            let mark = parser.mark();
            parser.expression();
            parser.close(mark, Kind::Condition);
            parser.expect(Kind::RightParen);
        });
    }

    fn loop_body(&mut self) {
        let mark = self.mark();
        if !self.is_at(Kind::Semicolon) {
            self.control_body();
        }
        self.close(mark, Kind::Body);
    }

    fn if_parts(&mut self) {
        self.condition();
        let then = self.mark();
        if !matches!(self.kind(), Kind::ElseWord | Kind::Semicolon) {
            self.control_body();
        }
        if self.is_at(Kind::Semicolon) && self.ahead(1) == Kind::ElseWord {
            self.advance();
        }
        self.close(then, Kind::Then);
        let has_else = self.is_at(Kind::ElseWord) && self.ahead(1) != Kind::Arrow;
        if has_else {
            self.advance();
            let other = self.mark();
            if !self.is_at(Kind::Semicolon) {
                self.control_body();
            }
            self.close(other, Kind::Else);
        }
    }

    fn when_parts(&mut self) {
        self.bracketed(false, |parser| {
            if parser.eat(Kind::LeftParen) {
                parser.when_subject();
                parser.expect(Kind::RightParen);
            }
        });
        self.bracketed(true, |parser| {
            parser.expect(Kind::LeftBrace);
            while !parser.is_end() && !parser.is_at(Kind::RightBrace) {
                parser.when_entry();
            }
            parser.expect(Kind::RightBrace);
        });
    }

    fn when_subject(&mut self) {
        let mark = self.mark();
        self.modifiers(Words::Nothing, AnnotationPlace::Declaration, &[]);
        if matches!(self.kind(), Kind::ValWord | Kind::VarWord) {
            let kind = self.property(false);
            self.close_bound(mark, kind, Binding::Documented);
        } else {
            self.expression();
        }
    }

    fn when_entry(&mut self) {
        let mark = self.mark();
        if !self.eat(Kind::ElseWord) {
            loop {
                let condition = self.mark();
                self.bracketed(false, Self::when_condition);
                self.close(condition, Kind::Element);
                if !self.eat(Kind::Comma) || self.is_at(Kind::Arrow) {
                    break;
                }
            }
        }
        if self.is_at(Kind::IfWord) {
            let guard = self.mark();
            self.advance();
            self.expression();
            self.close(guard, Kind::Element);
        }
        self.expect(Kind::Arrow);
        self.control_body();
        self.close(mark, Kind::WhenEntry);
        self.eat(Kind::Semicolon);
    }

    fn when_condition(&mut self) {
        match self.kind() {
            Kind::InWord | Kind::NotIn => {
                self.operation_reference();
                self.expression();
            }
            Kind::IsWord | Kind::NotIs => {
                self.advance();
                self.type_reference();
            }
            _ => self.expression(),
        }
    }

    fn try_parts(&mut self) {
        self.block();
        let handlers = self.mark();
        while self.at_word("catch") {
            let mark = self.mark();
            self.advance();
            self.value_parameters(false, true);
            self.block();
            self.close(mark, Kind::Catch);
        }
        if self.at_word("finally") {
            let mark = self.mark();
            self.advance();
            self.block();
            self.close(mark, Kind::Finally);
        }
        if !self.has_moved(handlers) {
            self.fail();
        }
    }

    fn for_parts(&mut self) {
        self.bracketed(false, |parser| {
            parser.expect(Kind::LeftParen);
            parser.loop_parameter();
            parser.expect(Kind::InWord);
            let range = parser.mark();
            parser.expression();
            parser.close(range, Kind::Element);
            parser.expect(Kind::RightParen);
        });
        self.loop_body();
    }

    fn loop_parameter(&mut self) {
        let mark = self.mark();
        self.modifiers(
            Words::Declaration,
            AnnotationPlace::Declaration,
            &[Kind::InWord, Kind::RightParen, Kind::Colon],
        );
        self.eat_val_or_var();
        if self.is_at(Kind::LeftParen) {
            let names = self.mark();
            self.destructured_names();
            self.close(names, Kind::Destructuring);
        } else {
            self.expect(Kind::Name);
        }
        if self.eat(Kind::Colon) {
            self.type_reference();
        }
        self.close(mark, Kind::ValueParameter);
    }
}
