//! What a call takes: arguments in parentheses or brackets, and trailing lambdas.

use super::{Kind, Parser};

impl Parser<'_> {
    /// The arguments of a call, if there are any here.
    pub(super) fn call_suffix(&mut self) -> bool {
        match self.current() {
            Kind::LPar => {
                self.value_arguments();
                self.trailing_lambdas();
                true
            }
            Kind::OpenAngle => {
                let start = self.checkpoint();
                if !self.type_arguments() {
                    self.restore(&start);
                    return false;
                }
                if self.is_at(Kind::LPar) && !self.has_newline_before() {
                    self.value_arguments();
                }
                self.trailing_lambdas();
                true
            }
            _ => self.trailing_lambdas(),
        }
    }

    fn trailing_lambdas(&mut self) -> bool {
        if self.by_clause == Some(self.newlines.len()) {
            return false;
        }
        let mut has_any = false;
        loop {
            let mark = self.mark();
            if !self.annotated_lambda(false) {
                return has_any;
            }
            self.done(mark, Kind::LambdaArgument);
            has_any = true;
        }
    }

    /// A lambda with its label and annotations; nothing is taken when there is none here. With `can_be_block`, braces
    /// without parameters are a block.
    pub(super) fn annotated_lambda(&mut self, can_be_block: bool) -> bool {
        if !matches!(self.current(), Kind::AtSign | Kind::LBrace) && !self.is_at_label() {
            return false;
        }
        let start = self.checkpoint();
        let mark = self.mark();
        let has_annotations = self.annotations();
        let label = self.mark();
        let has_label = self.is_at_label();
        if has_label {
            self.label_definition();
        }
        if !self.is_at(Kind::LBrace) {
            self.restore(&start);
            return false;
        }
        self.lambda(can_be_block);
        if has_label {
            self.done(label, Kind::LabeledExpression);
        }
        if has_annotations {
            self.done(mark, Kind::AnnotatedExpression);
        }
        true
    }

    /// `[a, b]` as a node of `kind`.
    pub(super) fn bracketed(&mut self, kind: Kind) {
        let mark = self.mark();
        self.newlines.push(false);
        self.bump();
        while !matches!(self.current(), Kind::RBracket | Kind::Eof) {
            self.expression();
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::RBracket);
        self.newlines.pop();
        self.done(mark, kind);
    }

    pub(super) fn value_arguments(&mut self) {
        let mark = self.mark();
        self.newlines.push(false);
        self.expect(Kind::LPar);
        while !matches!(self.current(), Kind::RPar | Kind::Eof) {
            let argument = self.mark();
            if self.is_at(Kind::Identifier) && self.ahead(1) == Kind::Assign {
                self.reference();
                self.done(argument, Kind::ValueArgumentName);
                self.bump();
            }
            self.accept(Kind::Mul);
            self.expression();
            self.done(argument, Kind::ValueArgument);
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::RPar);
        self.newlines.pop();
        self.done(mark, Kind::ValueArgumentList);
    }
}
