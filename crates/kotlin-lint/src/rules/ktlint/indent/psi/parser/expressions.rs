//! Expressions joined by operators, and what comes before and after an operand.

use super::super::kind::Kind;
use super::Parser;
use super::blocks::Braces;
use super::classes::Place;

/// How loose the loosest operator is.
const ASSIGNMENT: usize = 12;

/// How loosely an operator between two operands binds: `a * b` is 2, `a = b` is 12.
fn looseness(operator: Kind) -> Option<usize> {
    let level = match operator {
        Kind::AsWord | Kind::AsSafe => 1,
        Kind::Star | Kind::Slash => 2,
        Kind::Sign => 3,
        Kind::Range => 4,
        Kind::Name => 5,
        Kind::Elvis => 6,
        Kind::InWord | Kind::NotIn | Kind::IsWord | Kind::NotIs => 7,
        Kind::LessThan | Kind::GreaterThan | Kind::Compare => 8,
        Kind::Equality => 9,
        Kind::AndAnd => 10,
        Kind::OrOr => 11,
        Kind::Assign | Kind::OpAssign => ASSIGNMENT,
        _ => return None,
    };
    Some(level)
}

/// Whether the operator may start a line and still go on with the expression before it.
fn continues_line(operator: Kind) -> bool {
    matches!(
        operator,
        Kind::Dot
            | Kind::SafeDot
            | Kind::AsWord
            | Kind::AsSafe
            | Kind::Elvis
            | Kind::AndAnd
            | Kind::OrOr
    )
}

impl Parser<'_> {
    pub(super) fn expression(&mut self) {
        if !self.kind().starts_expression() {
            self.fail();
            return;
        }
        self.nested(|parser| parser.binary(ASSIGNMENT));
    }

    fn is_interrupted(&self) -> bool {
        !continues_line(self.kind()) && self.is_after_break()
    }

    /// Operands joined by operators no looser than `loosest`.
    fn binary(&mut self, loosest: usize) {
        let mark = self.mark();
        self.prefix();
        while !self.is_interrupted() {
            let operator = self.kind();
            let Some(level) = looseness(operator).filter(|level| *level <= loosest) else {
                return;
            };
            self.operation_reference();
            let kind = match operator {
                Kind::AsWord | Kind::AsSafe => {
                    self.type_reference_with(false);
                    Kind::BinaryWithType
                }
                Kind::IsWord | Kind::NotIs => {
                    self.type_reference_with(false);
                    Kind::IsExpression
                }
                _ => {
                    self.binary(level - 1);
                    Kind::BinaryExpression
                }
            };
            self.close(mark, kind);
        }
    }

    pub(super) fn operation_reference(&mut self) {
        let mark = self.mark();
        self.advance();
        self.close(mark, Kind::OperationReference);
    }

    fn prefix(&mut self) {
        let mark = self.mark();
        if self.is_at(Kind::AtSign) {
            if !self.local_declaration(false, Place::Local) {
                self.annotations();
                self.nested(Self::prefix);
                self.close(mark, Kind::AnnotatedExpression);
            }
            return;
        }
        if self.is_label() {
            self.label();
            self.nested(Self::prefix);
            self.close(mark, Kind::Element);
            return;
        }
        let is_operator = self.unjoined(|parser| {
            let is_operator = matches!(
                parser.kind(),
                Kind::Sign | Kind::MinusMinus | Kind::PlusPlus | Kind::Excl
            );
            if is_operator {
                parser.operation_reference();
            }
            is_operator
        });
        if is_operator {
            self.nested(Self::prefix);
            self.close(mark, Kind::PrefixExpression);
        } else {
            self.postfix();
        }
    }

    /// Whether `name@` is here.
    pub(super) fn is_label(&self) -> bool {
        let next = self.position + 1;
        self.is_at(Kind::Name) && self.kind_at(next) == Kind::AtSign && self.is_touching(next)
    }

    pub(super) fn label(&mut self) {
        let mark = self.mark();
        self.advance();
        self.advance();
        self.close(mark, Kind::Element);
    }

    /// The `@name` of `return@name`, if there is one.
    pub(super) fn label_reference(&mut self) {
        if self.is_at(Kind::AtSign) && !self.is_after_break() {
            let mark = self.mark();
            self.advance();
            self.expect(Kind::Name);
            self.close(mark, Kind::Element);
        }
    }

    fn postfix(&mut self) {
        let mark = self.mark();
        if self.is_at(Kind::ColonColon) {
            self.double_colon();
            self.close(mark, Kind::Element);
        } else {
            self.atom();
        }
        while !self.is_interrupted() {
            let Some(kind) = self.suffix() else {
                return;
            };
            self.close(mark, kind);
        }
    }

    /// Takes what goes on with the operand before it, if anything does; the element the two make.
    fn suffix(&mut self) -> Option<Kind> {
        match self.kind() {
            Kind::LeftBracket => {
                self.bracket_list();
                Some(Kind::ArrayAccess)
            }
            Kind::Dot => {
                self.selector();
                Some(Kind::DotQualified)
            }
            Kind::SafeDot => {
                self.selector();
                Some(Kind::SafeAccess)
            }
            Kind::PlusPlus | Kind::MinusMinus | Kind::ExclExcl => {
                self.operation_reference();
                Some(Kind::PostfixExpression)
            }
            Kind::ColonColon | Kind::Quest => {
                self.double_colon();
                Some(Kind::Element)
            }
            _ => self.call_suffix().then_some(Kind::CallExpression),
        }
    }

    /// `::name` or `::class`, after the `?` of a nullable type if there are any.
    fn double_colon(&mut self) {
        while self.eat(Kind::Quest) {}
        self.expect(Kind::ColonColon);
        if !self.eat(Kind::ClassWord) {
            self.simple_name();
        }
    }

    /// The dot and the name or call after it.
    fn selector(&mut self) {
        self.advance();
        let mark = self.mark();
        self.atom();
        if !self.is_after_break() && self.call_suffix() {
            self.close(mark, Kind::CallExpression);
        }
    }

    /// Takes the `<T>(…) { }` of a call, if there is one.
    fn call_suffix(&mut self) -> bool {
        match self.kind() {
            Kind::LeftParen => self.value_arguments(),
            Kind::LessThan => {
                if !self.try_type_arguments() {
                    return false;
                }
                if self.is_at(Kind::LeftParen) && !self.is_after_break() {
                    self.value_arguments();
                }
            }
            _ => return self.trailing_lambdas(),
        }
        self.trailing_lambdas();
        true
    }

    fn trailing_lambdas(&mut self) -> bool {
        if self.reading.brackets_in_delegate == Some(0) {
            return false;
        }
        let start = self.mark();
        loop {
            let mark = self.mark();
            if !self.annotated_lambda(Braces::Lambda) {
                return self.has_moved(start);
            }
            self.close(mark, Kind::Element);
        }
    }

    /// The `(a, name = b, *c)` of a call.
    pub(super) fn value_arguments(&mut self) {
        let list = self.mark();
        self.comma_list(|parser| {
            let mark = parser.mark();
            let is_named = parser.is_at(Kind::Name) && parser.ahead(1) == Kind::Assign;
            if is_named {
                parser.simple_name();
                parser.close(mark, Kind::Element);
                parser.advance();
            }
            parser.eat(Kind::Star);
            parser.expression();
            parser.close(mark, Kind::ValueArgument);
        });
        self.close(list, Kind::ValueArgumentList);
    }
}
