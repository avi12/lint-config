//! String literals and lambdas.

use super::super::build::Binding;
use super::{Kind, Parser};

impl Parser<'_> {
    pub(super) fn string(&mut self) {
        let mark = self.mark();
        if self.accept(Kind::InterpolationPrefix) {
            self.done(mark, Kind::StringInterpolationPrefix);
        }
        self.expect(Kind::OpenQuote);
        while !matches!(self.current(), Kind::ClosingQuote | Kind::Eof) {
            self.string_entry();
        }
        self.expect(Kind::ClosingQuote);
        self.done(mark, Kind::StringTemplate);
    }

    fn string_entry(&mut self) {
        let mark = self.mark();
        let kind = match self.current() {
            Kind::RegularStringPart => {
                self.bump();
                Kind::LiteralStringTemplateEntry
            }
            Kind::EscapeSequence => {
                self.bump();
                Kind::EscapeStringTemplateEntry
            }
            Kind::ShortEntryStart => {
                self.bump();
                let name = self.mark();
                if self.accept(Kind::ThisKeyword) {
                    self.done(name, Kind::ReferenceExpression);
                    self.done(name, Kind::ThisExpression);
                } else {
                    self.reference();
                }
                Kind::ShortStringTemplateEntry
            }
            Kind::LongEntryStart => {
                self.bump();
                self.expression();
                self.expect(Kind::LongEntryEnd);
                Kind::LongStringTemplateEntry
            }
            _ => return self.fail(),
        };
        self.done(mark, kind);
    }

    /// `{ a, b -> statements }`; with `can_be_block`, braces without parameters are a block.
    pub(super) fn lambda(&mut self, can_be_block: bool) {
        let mark = self.mark();
        self.newlines.push(true);
        self.bump();
        let has_parameters = self.lambda_parameters();
        if can_be_block && !has_parameters {
            self.statements(false);
            self.expect(Kind::RBrace);
            self.newlines.pop();
            self.done(mark, Kind::Block);
            return;
        }
        let body = self.mark();
        self.statements(false);
        self.done_bound(body, Kind::Block, Binding::All);
        self.expect(Kind::RBrace);
        self.newlines.pop();
        self.done(mark, Kind::FunctionLiteral);
        self.done(mark, Kind::LambdaExpression);
    }

    /// The parameters and the arrow of a lambda; nothing is taken when it has no arrow.
    fn lambda_parameters(&mut self) -> bool {
        if self.accept(Kind::Arrow) {
            return true;
        }
        if !matches!(self.current(), Kind::Identifier | Kind::LPar) {
            return false;
        }
        let start = self.checkpoint();
        let mark = self.mark();
        while !matches!(self.current(), Kind::Arrow | Kind::Eof) {
            let parameter = self.mark();
            if self.is_at(Kind::LPar) {
                self.destructuring_names();
                self.done(parameter, Kind::DestructuringDeclaration);
            } else {
                self.expect(Kind::Identifier);
            }
            if self.accept(Kind::Colon) {
                self.type_reference();
            }
            self.done(parameter, Kind::ValueParameter);
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.done(mark, Kind::ValueParameterList);
        if self.accept(Kind::Arrow) {
            return true;
        }
        self.restore(&start);
        false
    }
}
