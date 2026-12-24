//! Statements and control structures.

use super::super::build::Binding;
use super::{Kind, Parser};

/// What starts a statement but no expression.
pub(super) const DECLARATION_KEYWORDS: [Kind; 5] = [
    Kind::ClassKeyword,
    Kind::InterfaceKeyword,
    Kind::ValKeyword,
    Kind::VarKeyword,
    Kind::TypeAliasKeyword,
];

impl Parser<'_> {
    /// Statements up to a closing brace or the end; those of a script need no separator.
    pub(super) fn statements(&mut self, is_script: bool) {
        while self.accept(Kind::Semicolon) {}
        while !matches!(self.current(), Kind::RBrace | Kind::Eof) {
            self.statement(is_script);
            let is_separated = is_script
                || self.has_newline_before()
                || matches!(self.current(), Kind::Semicolon | Kind::RBrace | Kind::Eof);
            if !is_separated {
                self.fail();
            }
            while self.accept(Kind::Semicolon) {}
        }
    }

    fn statement(&mut self, is_script: bool) {
        if self.local_declaration(is_script) {
            return;
        }
        let mark = self.mark();
        self.line_expression();
        if is_script {
            self.done(mark, Kind::ScriptInitializer);
        }
    }

    /// An expression whose annotations may stand on lines of their own.
    fn line_expression(&mut self) {
        if !self.is_at(Kind::AtSign) {
            self.expression();
            return;
        }
        let start = self.checkpoint();
        let mark = self.mark();
        self.annotations();
        if !self.has_newline_before() {
            self.restore(&start);
            self.expression();
            return;
        }
        self.line_expression();
        self.done(mark, Kind::AnnotatedExpression);
    }

    fn can_start_declaration(&self) -> bool {
        self.is_at_modifier()
            || matches!(
                self.current(),
                Kind::AtSign
                    | Kind::ClassKeyword
                    | Kind::InterfaceKeyword
                    | Kind::FunKeyword
                    | Kind::ValKeyword
                    | Kind::VarKeyword
                    | Kind::TypeAliasKeyword
                    | Kind::ObjectKeyword
            )
    }

    /// A declaration among statements; nothing is taken when there is none here.
    pub(super) fn local_declaration(&mut self, has_accessors: bool) -> bool {
        if !self.can_start_declaration() {
            return false;
        }
        let start = self.checkpoint();
        let mark = self.mark();
        let modifiers = self.modifier_list(&[]);
        let is_object_literal =
            self.is_at(Kind::ObjectKeyword) && matches!(self.ahead(1), Kind::Colon | Kind::LBrace);
        let kind = if is_object_literal {
            None
        } else {
            self.declaration(modifiers, has_accessors)
        };
        let Some(kind) = kind else {
            self.restore(&start);
            return false;
        };
        let is_variable = matches!(kind, Kind::Property | Kind::DestructuringDeclaration);
        let binding = if is_variable {
            Binding::Documented
        } else {
            Binding::Commented
        };
        self.done_bound(mark, kind, binding);
        true
    }

    pub(super) fn control_structure(&mut self) {
        let mark = self.mark();
        let kind = match self.current() {
            Kind::ThrowKeyword => {
                self.bump();
                self.expression();
                Kind::Throw
            }
            Kind::ReturnKeyword => {
                self.bump();
                self.label_reference();
                if self.can_start_expression() && !self.is_at_line_end() {
                    self.expression();
                }
                Kind::Return
            }
            Kind::ContinueKeyword => self.jump(Kind::Continue),
            Kind::BreakKeyword => self.jump(Kind::Break),
            Kind::IfKeyword => self.if_rest(),
            Kind::WhenKeyword => self.when_rest(),
            Kind::TryKeyword => self.try_rest(),
            Kind::ForKeyword => self.for_rest(),
            Kind::WhileKeyword => {
                self.bump();
                self.condition();
                self.loop_body();
                Kind::While
            }
            Kind::DoKeyword => {
                self.bump();
                if !self.is_at(Kind::WhileKeyword) {
                    self.loop_body();
                }
                self.expect(Kind::WhileKeyword);
                self.condition();
                Kind::DoWhile
            }
            _ => return self.fail(),
        };
        self.done(mark, kind);
    }

    fn jump(&mut self, kind: Kind) -> Kind {
        self.bump();
        self.label_reference();
        kind
    }

    /// Whether the current token can be the first of an expression, which decides if `return` has a value.
    fn can_start_expression(&self) -> bool {
        !matches!(
            self.current(),
            Kind::Eof
                | Kind::Semicolon
                | Kind::RBrace
                | Kind::RPar
                | Kind::RBracket
                | Kind::Comma
                | Kind::Arrow
                | Kind::ElseKeyword
                | Kind::LongEntryEnd
                | Kind::Elvis
                | Kind::Dot
                | Kind::SafeAccess
                | Kind::AndAnd
                | Kind::OrOr
                | Kind::Colon
                | Kind::Assign
        ) && !DECLARATION_KEYWORDS.contains(&self.current())
    }

    fn condition(&mut self) {
        self.newlines.push(false);
        self.expect(Kind::LPar);
        let mark = self.mark();
        self.expression();
        self.done(mark, Kind::Condition);
        self.expect(Kind::RPar);
        self.newlines.pop();
    }

    fn controlled_body(&mut self) {
        if !self.annotated_lambda(true) {
            self.line_expression();
        }
    }

    fn loop_body(&mut self) {
        let mark = self.mark();
        if !self.is_at(Kind::Semicolon) {
            self.controlled_body();
        }
        self.done(mark, Kind::Body);
    }

    fn if_rest(&mut self) -> Kind {
        self.bump();
        self.condition();
        let then = self.mark();
        if !matches!(self.current(), Kind::ElseKeyword | Kind::Semicolon) {
            self.controlled_body();
        }
        if self.is_at(Kind::Semicolon) && self.ahead(1) == Kind::ElseKeyword {
            self.bump();
        }
        self.done(then, Kind::Then);
        if self.is_at(Kind::ElseKeyword) && self.ahead(1) != Kind::Arrow {
            self.bump();
            let other = self.mark();
            if !self.is_at(Kind::Semicolon) {
                self.controlled_body();
            }
            self.done(other, Kind::Else);
        }
        Kind::IfExpression
    }

    fn for_rest(&mut self) -> Kind {
        self.bump();
        self.newlines.push(false);
        self.expect(Kind::LPar);
        let mark = self.mark();
        self.modifier_list(&[Kind::InKeyword, Kind::RPar, Kind::Colon]);
        if self.is_at(Kind::LPar) {
            let names = self.mark();
            self.destructuring_names();
            self.done(names, Kind::DestructuringDeclaration);
        } else {
            self.expect(Kind::Identifier);
            if self.accept(Kind::Colon) {
                self.type_reference();
            }
        }
        self.done(mark, Kind::ValueParameter);
        self.expect(Kind::InKeyword);
        let range = self.mark();
        self.expression();
        self.done(range, Kind::LoopRange);
        self.expect(Kind::RPar);
        self.newlines.pop();
        self.loop_body();
        Kind::For
    }

    fn try_rest(&mut self) -> Kind {
        self.bump();
        self.block();
        let mut has_handler = false;
        while self.is_at_word("catch") {
            has_handler = true;
            let mark = self.mark();
            self.bump_as(Kind::SoftKeyword);
            self.parameter_list(Self::value_parameter);
            self.block();
            self.done(mark, Kind::Catch);
        }
        if self.is_at_word("finally") {
            has_handler = true;
            let mark = self.mark();
            self.bump_as(Kind::SoftKeyword);
            self.block();
            self.done(mark, Kind::Finally);
        }
        if !has_handler {
            self.fail();
        }
        Kind::Try
    }

    fn when_rest(&mut self) -> Kind {
        self.bump();
        self.newlines.push(false);
        if self.accept(Kind::LPar) {
            if !self.local_declaration(false) {
                self.expression();
            }
            self.expect(Kind::RPar);
        }
        self.newlines.pop();
        self.newlines.push(true);
        self.expect(Kind::LBrace);
        while !matches!(self.current(), Kind::RBrace | Kind::Eof) {
            self.when_entry();
        }
        self.expect(Kind::RBrace);
        self.newlines.pop();
        Kind::When
    }

    fn when_entry(&mut self) {
        let mark = self.mark();
        if !self.accept(Kind::ElseKeyword) {
            loop {
                self.when_condition();
                if !self.accept(Kind::Comma) || self.is_at(Kind::Arrow) {
                    break;
                }
            }
        }
        if self.is_at(Kind::IfKeyword) {
            let guard = self.mark();
            self.bump();
            self.expression();
            self.done(guard, Kind::WhenEntryGuard);
        }
        self.expect(Kind::Arrow);
        self.controlled_body();
        self.done(mark, Kind::WhenEntry);
        self.accept(Kind::Semicolon);
    }

    fn when_condition(&mut self) {
        let mark = self.mark();
        self.newlines.push(false);
        let kind = match self.current() {
            Kind::InKeyword | Kind::NotIn => {
                self.bump();
                self.done(mark, Kind::OperationReference);
                self.expression();
                Kind::WhenConditionInRange
            }
            Kind::IsKeyword | Kind::NotIs => {
                self.bump();
                self.type_reference();
                Kind::WhenConditionIsPattern
            }
            _ => {
                self.expression();
                Kind::WhenConditionWithExpression
            }
        };
        self.newlines.pop();
        self.done(mark, kind);
    }
}
