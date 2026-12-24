//! Operands: names, literals, strings and what stands in brackets.

use super::super::kind::Kind;
use super::Parser;
use super::blocks::Braces;
use super::classes::{ObjectName, Place};

impl Parser<'_> {
    pub(super) fn simple_name(&mut self) {
        let mark = self.mark();
        self.expect(Kind::Name);
        self.close(mark, Kind::Element);
    }

    pub(super) fn atom(&mut self) {
        match self.kind() {
            Kind::Name => {
                let is_context = self.at_word("context") && self.ahead(1) == Kind::LeftParen;
                if !(is_context && self.local_declaration(true, Place::Local)) {
                    self.simple_name();
                }
            }
            Kind::LeftParen => self.parenthesized(),
            Kind::LeftBracket => self.bracket_list(),
            Kind::ThisWord | Kind::SuperWord => self.receiver(),
            Kind::ObjectWord => {
                let mark = self.mark();
                self.object(ObjectName::Absent);
                self.close(mark, Kind::ObjectDeclaration);
                self.close(mark, Kind::Element);
            }
            Kind::LeftBrace => self.function_literal(Braces::Lambda),
            Kind::QuotePrefix | Kind::OpenQuote => self.string(),
            Kind::TrueWord | Kind::FalseWord | Kind::NullWord | Kind::Number | Kind::Character => {
                let mark = self.mark();
                self.advance();
                self.close(mark, Kind::Element);
            }
            Kind::ClassWord
            | Kind::InterfaceWord
            | Kind::FunWord
            | Kind::ValWord
            | Kind::VarWord
            | Kind::TypeAliasWord => {
                if !self.local_declaration(self.is_after_break(), Place::Local) {
                    self.fail();
                }
            }
            _ => self.control(),
        }
    }

    fn parenthesized(&mut self) {
        let mark = self.mark();
        self.bracketed(false, |parser| {
            parser.advance();
            parser.expression();
            parser.expect(Kind::RightParen);
        });
        self.close(mark, Kind::Parenthesized);
    }

    /// `[a, b]`: a literal or the indices of an access.
    pub(super) fn bracket_list(&mut self) {
        let mark = self.mark();
        self.bracketed(false, |parser| {
            parser.advance();
            while !parser.is_end() && !parser.is_at(Kind::RightBracket) {
                parser.expression();
                if !parser.eat(Kind::Comma) {
                    break;
                }
            }
            parser.expect(Kind::RightBracket);
        });
        self.close(mark, Kind::Element);
    }

    /// `this@Outer` or `super<Base>@Outer`.
    fn receiver(&mut self) {
        let mark = self.mark();
        let is_super = self.is_at(Kind::SuperWord);
        self.advance();
        self.close(mark, Kind::Element);
        let base = self.mark();
        if is_super && self.is_at(Kind::LessThan) {
            self.bracketed(false, |parser| {
                parser.advance();
                parser.type_reference();
                parser.expect(Kind::GreaterThan);
            });
        }
        if self.has_failed {
            self.undo(base);
        }
        self.label_reference();
        self.close(mark, Kind::Element);
    }

    fn string(&mut self) {
        let template = self.mark();
        if self.is_at(Kind::QuotePrefix) {
            let prefix = self.mark();
            self.advance();
            self.close(prefix, Kind::Element);
        }
        self.expect(Kind::OpenQuote);
        while !self.is_end() && !self.is_at(Kind::CloseQuote) {
            self.string_entry();
        }
        self.expect(Kind::CloseQuote);
        self.close(template, Kind::StringTemplate);
    }

    fn string_entry(&mut self) {
        let entry = self.mark();
        let start = self.kind();
        self.advance();
        let kind = match start {
            Kind::StringPart => Kind::LiteralEntry,
            Kind::Escape => Kind::Element,
            Kind::ShortEntryStart => {
                let name = self.mark();
                self.advance();
                self.close(name, Kind::Element);
                Kind::Element
            }
            Kind::LongEntryStart => {
                self.expression();
                self.expect(Kind::LongEntryEnd);
                Kind::LongEntry
            }
            _ => {
                self.fail();
                Kind::Element
            }
        };
        self.close(entry, kind);
    }
}
