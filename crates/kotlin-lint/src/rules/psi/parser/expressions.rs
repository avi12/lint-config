//! Expressions: operators, calls and what they are made of.

use super::control::DECLARATION_KEYWORDS;
use super::{Kind, Parser};

/// How tightly each binary operator binds, the tightest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Precedence {
    Prefix,
    Cast,
    Multiplicative,
    Additive,
    Range,
    Infix,
    Elvis,
    InOrIs,
    Comparison,
    Equality,
    Conjunction,
    Disjunction,
    Assignment,
}

impl Precedence {
    fn of_operator(kind: Kind) -> Option<Self> {
        Some(match kind {
            Kind::AsKeyword | Kind::AsSafe => Self::Cast,
            Kind::Mul | Kind::Div | Kind::Perc => Self::Multiplicative,
            Kind::Plus | Kind::Minus => Self::Additive,
            Kind::Range | Kind::RangeUntil => Self::Range,
            Kind::Identifier => Self::Infix,
            Kind::Elvis => Self::Elvis,
            Kind::InKeyword | Kind::NotIn | Kind::IsKeyword | Kind::NotIs => Self::InOrIs,
            Kind::OpenAngle | Kind::CloseAngle | Kind::LtEq | Kind::GtEq => Self::Comparison,
            Kind::EqEq | Kind::ExclEq | Kind::EqEqEq | Kind::ExclEqEq => Self::Equality,
            Kind::AndAnd => Self::Conjunction,
            Kind::OrOr => Self::Disjunction,
            Kind::Assign
            | Kind::PlusEq
            | Kind::MinusEq
            | Kind::MulEq
            | Kind::DivEq
            | Kind::PercEq => Self::Assignment,
            _ => return None,
        })
    }

    const fn tighter(self) -> Self {
        match self {
            Self::Prefix | Self::Cast => Self::Prefix,
            Self::Multiplicative => Self::Cast,
            Self::Additive => Self::Multiplicative,
            Self::Range => Self::Additive,
            Self::Infix => Self::Range,
            Self::Elvis => Self::Infix,
            Self::InOrIs => Self::Elvis,
            Self::Comparison => Self::InOrIs,
            Self::Equality => Self::Comparison,
            Self::Conjunction => Self::Equality,
            Self::Disjunction => Self::Conjunction,
            Self::Assignment => Self::Disjunction,
        }
    }
}

/// The operators that carry an expression on to the next line.
const CROSS_LINES: [Kind; 8] = [
    Kind::Dot,
    Kind::SafeAccess,
    Kind::Colon,
    Kind::AsKeyword,
    Kind::AsSafe,
    Kind::Elvis,
    Kind::AndAnd,
    Kind::OrOr,
];

impl Parser<'_> {
    pub(super) fn expression(&mut self) {
        if DECLARATION_KEYWORDS.contains(&self.current()) {
            self.fail();
        }
        self.binary(Precedence::Assignment);
    }

    /// Whether a line break ends the expression before the current token.
    fn is_interrupted(&self) -> bool {
        !CROSS_LINES.contains(&self.current()) && self.has_newline_before()
    }

    /// An expression of operators up to `loosest`; gives the tightest precedence that may still follow.
    fn binary(&mut self, loosest: Precedence) -> Precedence {
        let mark = self.mark();
        self.prefix();
        let mut tightest = Precedence::Cast;
        while !self.is_interrupted() {
            let operator = self.current();
            let Some(precedence) = Precedence::of_operator(operator) else {
                break;
            };
            if precedence > loosest || precedence < tightest {
                break;
            }
            self.operation_reference();
            let kind = match operator {
                Kind::AsKeyword | Kind::AsSafe => {
                    self.type_operand();
                    tightest = Precedence::Cast;
                    Kind::BinaryWithType
                }
                Kind::IsKeyword | Kind::NotIs => {
                    self.type_operand();
                    tightest = Precedence::InOrIs;
                    Kind::IsExpression
                }
                _ => {
                    tightest = self.binary(precedence.tighter());
                    Kind::BinaryExpression
                }
            };
            self.done(mark, kind);
        }
        tightest
    }

    fn operation_reference(&mut self) {
        let mark = self.mark();
        self.bump();
        self.done(mark, Kind::OperationReference);
    }

    /// Whether the current name is followed by `@` without a space: a label.
    pub(super) fn is_at_label(&self) -> bool {
        self.is_at(Kind::Identifier) && self.ahead(1) == Kind::AtSign && self.is_next_adjacent()
    }

    pub(super) fn label_definition(&mut self) {
        let mark = self.mark();
        self.bump();
        self.bump();
        self.done(mark, Kind::Label);
        self.done(mark, Kind::LabelQualifier);
    }

    fn prefix(&mut self) {
        let mark = self.mark();
        match self.current() {
            Kind::AtSign => {
                if !self.local_declaration(false) {
                    self.annotations();
                    self.prefix();
                    self.done(mark, Kind::AnnotatedExpression);
                }
            }
            Kind::Minus | Kind::Plus | Kind::MinusMinus | Kind::PlusPlus | Kind::Excl => {
                self.operation_reference();
                self.prefix();
                self.done(mark, Kind::PrefixExpression);
            }
            Kind::ExclExcl => {
                self.bump_half(Kind::Excl);
                self.done(mark, Kind::OperationReference);
                self.prefix();
                self.done(mark, Kind::PrefixExpression);
            }
            _ if self.is_at_label() => {
                self.label_definition();
                self.prefix();
                self.done(mark, Kind::LabeledExpression);
            }
            _ => self.postfix(),
        }
    }

    fn postfix(&mut self) {
        let mark = self.mark();
        if self.is_at(Kind::ColonColon) {
            let kind = self.double_colon();
            self.done(mark, kind);
        } else {
            self.atom();
        }
        while !self.is_interrupted() {
            let Some(kind) = self.suffix() else {
                break;
            };
            self.done(mark, kind);
        }
    }

    /// One more piece after an expression, and what the two are together.
    fn suffix(&mut self) -> Option<Kind> {
        match self.current() {
            Kind::LBracket => {
                self.bracketed(Kind::Indices);
                Some(Kind::ArrayAccessExpression)
            }
            Kind::Dot => {
                self.selector();
                Some(Kind::DotQualifiedExpression)
            }
            Kind::SafeAccess => {
                self.selector();
                Some(Kind::SafeAccessExpression)
            }
            Kind::PlusPlus | Kind::MinusMinus | Kind::ExclExcl => {
                self.operation_reference();
                Some(Kind::PostfixExpression)
            }
            Kind::ColonColon => Some(self.double_colon()),
            Kind::Quest if self.is_nullable_reference() => {
                while self.accept(Kind::Quest) {}
                Some(self.double_colon())
            }
            _ => self.call_suffix().then_some(Kind::CallExpression),
        }
    }

    /// Whether question marks and then `::` follow: `String?::length`.
    fn is_nullable_reference(&self) -> bool {
        let mut count = 1;
        while self.ahead(count) == Kind::Quest {
            count += 1;
        }
        self.ahead(count) == Kind::ColonColon
    }

    fn double_colon(&mut self) -> Kind {
        self.bump();
        if self.accept(Kind::ClassKeyword) {
            return Kind::ClassLiteralExpression;
        }
        self.reference();
        if self.is_at(Kind::LPar) && !self.has_newline_before() {
            self.fail();
        }
        Kind::CallableReferenceExpression
    }

    /// A dot and the name or call after it.
    fn selector(&mut self) {
        self.bump();
        let mark = self.mark();
        self.atom();
        if !self.has_newline_before() && self.call_suffix() {
            self.done(mark, Kind::CallExpression);
        }
    }

    fn atom(&mut self) {
        let mark = self.mark();
        match self.current() {
            Kind::LPar => {
                self.newlines.push(false);
                self.bump();
                self.expression();
                self.expect(Kind::RPar);
                self.newlines.pop();
                self.done(mark, Kind::Parenthesized);
            }
            Kind::LBracket => self.bracketed(Kind::CollectionLiteralExpression),
            Kind::ThisKeyword | Kind::SuperKeyword => self.receiver_keyword(),
            Kind::ObjectKeyword => self.object_literal(),
            Kind::Identifier => self.reference(),
            Kind::LBrace => self.lambda(false),
            Kind::InterpolationPrefix | Kind::OpenQuote => self.string(),
            Kind::Literal | Kind::TrueKeyword | Kind::FalseKeyword | Kind::NullKeyword => {
                self.bump();
                self.done(mark, Kind::Constant);
            }
            _ if self.is_at_misplaced_declaration() => self.fail(),
            _ => {
                if !self.local_declaration(false) {
                    self.control_structure();
                }
            }
        }
    }

    /// Whether a declaration on the next line stands where an operand should: only a nameless function can be one.
    fn is_at_misplaced_declaration(&self) -> bool {
        let is_declaration = match self.current() {
            Kind::FunKeyword => self.ahead(1) == Kind::Identifier && self.ahead(2) == Kind::LPar,
            Kind::ClassKeyword
            | Kind::InterfaceKeyword
            | Kind::ValKeyword
            | Kind::VarKeyword
            | Kind::TypeAliasKeyword => true,
            _ => false,
        };
        is_declaration && self.has_newline_before()
    }

    /// `this@label`, `super<Type>@label`.
    fn receiver_keyword(&mut self) {
        let mark = self.mark();
        let kind = if self.is_at(Kind::ThisKeyword) {
            Kind::ThisExpression
        } else {
            Kind::SuperExpression
        };
        self.bump();
        self.done(mark, Kind::ReferenceExpression);
        if kind == Kind::SuperExpression && self.is_at(Kind::OpenAngle) {
            let start = self.checkpoint();
            self.newlines.push(false);
            self.bump();
            self.type_reference();
            let is_closed = self.accept(Kind::CloseAngle);
            self.newlines.pop();
            if !is_closed {
                self.restore(&start);
            }
        }
        self.label_reference();
        self.done(mark, kind);
    }

    /// The `@label` right after `this`, `return` and the like.
    pub(super) fn label_reference(&mut self) {
        let before = self
            .position
            .checked_sub(1)
            .and_then(|index| self.tokens.get(index));
        let is_adjacent = before
            .zip(self.token(0))
            .is_some_and(|(before, label)| before.end == label.start);
        if self.is_at(Kind::AtSign) && is_adjacent {
            let mark = self.mark();
            self.bump();
            self.expect(Kind::Identifier);
            self.done(mark, Kind::Label);
            self.done(mark, Kind::LabelQualifier);
        }
    }
}
