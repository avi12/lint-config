//! The file itself, functions, properties and their parameters.

use super::super::build::Binding;
use super::{Kind, Limit, Parser};

impl Parser<'_> {
    pub(super) fn file(&mut self, is_script: bool) {
        self.file_annotations();
        if self.is_at(Kind::PackageKeyword) {
            let mark = self.mark();
            self.bump();
            if self.has_newline_before() {
                self.fail();
            }
            self.dotted_name();
            self.accept(Kind::Semicolon);
            self.done(mark, Kind::PackageDirective);
        }
        self.imports();
        if is_script {
            let mark = self.mark();
            self.statements(true);
            // The comments above the first statement are in them, so that it can take its own
            self.done_bound(mark, Kind::Block, Binding::All);
            self.done_bound(mark, Kind::Script, Binding::All);
        }
        while !self.is_at(Kind::Eof) {
            self.top_level_declaration();
        }
        self.done_bound(0, Kind::File, Binding::All);
    }

    fn file_annotations(&mut self) {
        let mark = self.mark();
        while self.is_at_file_annotation() {
            self.annotation_or_list(false);
        }
        self.done(mark, Kind::FileAnnotationList);
    }

    /// `a.b.c`, each name on the line of the dot before it.
    fn dotted_name(&mut self) {
        let mark = self.mark();
        self.reference();
        while self.is_at(Kind::Dot) && self.ahead(1) != Kind::Mul {
            self.bump();
            if self.has_newline_before() {
                self.fail();
            }
            self.reference();
            self.done(mark, Kind::DotQualifiedExpression);
        }
    }

    fn imports(&mut self) {
        let list = self.mark();
        while self.is_at_word("import") {
            let mark = self.mark();
            self.bump_as(Kind::SoftKeyword);
            if self.has_newline_before() {
                self.fail();
            }
            self.dotted_name();
            if self.accept(Kind::Dot) {
                self.expect(Kind::Mul);
            }
            if self.is_at(Kind::AsKeyword) {
                let alias = self.mark();
                self.bump();
                self.expect(Kind::Identifier);
                self.done(alias, Kind::ImportAlias);
            }
            self.accept(Kind::Semicolon);
            self.done_bound(mark, Kind::ImportDirective, Binding::Trailing);
        }
        self.done(list, Kind::ImportList);
    }

    fn top_level_declaration(&mut self) {
        if self.accept(Kind::Semicolon) {
            return;
        }
        let mark = self.mark();
        let modifiers = self.modifier_list(&[]);
        match self.declaration(modifiers, true) {
            // Only a local variable can be destructured
            Some(Kind::DestructuringDeclaration) | None => self.fail(),
            Some(kind) => self.done_bound(mark, kind, Binding::Commented),
        }
    }

    pub(super) fn type_alias(&mut self) {
        self.bump();
        self.expect(Kind::Identifier);
        self.type_parameters();
        self.expect(Kind::Assign);
        self.type_reference();
        self.accept(Kind::Semicolon);
    }

    pub(super) fn function(&mut self) {
        self.bump();
        self.type_parameters();
        self.receiver();
        self.accept(Kind::Identifier);
        self.type_parameters();
        self.parameter_list(Self::value_parameter);
        if self.accept(Kind::Colon) {
            self.type_reference();
        }
        self.type_constraints();
        if !self.accept(Kind::Semicolon) {
            self.function_body();
        }
    }

    /// The block or `= expression` of a function or an accessor, if it has one.
    fn function_body(&mut self) {
        if self.is_at(Kind::LBrace) {
            self.block();
        } else if self.accept(Kind::Assign) {
            self.expression();
            self.accept(Kind::Semicolon);
        }
    }

    /// `(a, b)` with each parameter read by `parameter`.
    pub(super) fn parameter_list(&mut self, parameter: fn(&mut Self)) {
        let mark = self.mark();
        self.newlines.push(false);
        self.expect(Kind::LPar);
        while !matches!(self.current(), Kind::RPar | Kind::Eof) {
            parameter(self);
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::RPar);
        self.newlines.pop();
        self.done(mark, Kind::ValueParameterList);
    }

    pub(super) fn value_parameter(&mut self) {
        let mark = self.mark();
        self.modifier_list(&[Kind::Comma, Kind::Colon, Kind::Assign, Kind::RPar]);
        if matches!(self.current(), Kind::ValKeyword | Kind::VarKeyword) {
            self.bump();
        }
        self.expect(Kind::Identifier);
        // Only an anonymous function and a setter may leave the type out; that is not checked here
        if self.accept(Kind::Colon) {
            self.type_reference();
        }
        if self.accept(Kind::Assign) {
            self.expression();
        }
        self.done_bound(mark, Kind::ValueParameter, Binding::Documented);
    }

    /// The type before the last dot in front of a function's or property's name.
    fn receiver(&mut self) {
        let Some(position) = self.last_receiver_dot() else {
            return;
        };
        let is_half = self
            .tokens
            .get(position)
            .is_some_and(|token| token.kind == Kind::SafeAccess);
        let outer = self.limit.replace(Limit { position, is_half });
        self.type_operand();
        let is_whole = self.position == position;
        self.limit = outer;
        if is_whole {
            self.expect(Kind::Dot);
        } else {
            self.fail();
        }
    }

    /// The position of the dot between a receiver type and the name, when there is one.
    fn last_receiver_dot(&self) -> Option<usize> {
        let mut depth = 0_usize;
        let mut found = None;
        let mut previous = Kind::Eof;
        for ahead in 0.. {
            let kind = self.ahead(ahead);
            let is_outside = depth == 0;
            let is_after_name = is_outside && previous == Kind::Identifier;
            match kind {
                Kind::Dot | Kind::SafeAccess if is_outside => found = Some(self.position + ahead),
                Kind::LPar | Kind::Identifier if is_after_name => return found,
                Kind::OpenAngle | Kind::LPar | Kind::LBracket => depth += 1,
                Kind::CloseAngle | Kind::RPar | Kind::RBracket if !is_outside => depth -= 1,
                Kind::Colon if previous == Kind::AtSign => continue,
                Kind::Identifier | Kind::AtSign | Kind::Quest | Kind::Dot | Kind::SafeAccess => {}
                Kind::Eof | Kind::LBrace | Kind::RBrace | Kind::Semicolon | Kind::Assign => {
                    return found;
                }
                _ if is_outside => return found,
                _ => {}
            }
            let is_annotation_name = previous == Kind::AtSign && kind == Kind::Identifier;
            previous = if is_annotation_name {
                Kind::AtSign
            } else {
                kind
            };
        }
        found
    }

    /// A `val` or `var` after its modifiers; what it turned out to be.
    pub(super) fn property(&mut self, has_accessors: bool) -> Kind {
        self.bump();
        self.type_parameters();
        let is_destructuring = self.is_at(Kind::LPar) && self.last_receiver_dot().is_none();
        let before_receiver = self.position;
        // A name on the next line belongs to what follows, unless a type or value shows otherwise
        let mut is_in_doubt = false;
        if is_destructuring {
            self.destructuring_names();
        } else {
            self.receiver();
            is_in_doubt = self.position == before_receiver && self.has_newline_before();
            self.expect(Kind::Identifier);
        }
        if self.is_at(Kind::Colon) {
            is_in_doubt = false;
            if is_destructuring {
                self.fail();
            }
            self.bump();
            self.type_reference();
        }
        self.type_constraints();
        if self.is_at_word("by") {
            let mark = self.mark();
            self.bump_as(Kind::SoftKeyword);
            self.expression();
            self.done(mark, Kind::PropertyDelegate);
        } else if self.accept(Kind::Assign) {
            self.expression();
        } else if is_in_doubt {
            self.fail();
        }
        if has_accessors {
            self.accessors();
        }
        if is_destructuring {
            Kind::DestructuringDeclaration
        } else {
            Kind::Property
        }
    }

    /// `(a, b: Int)`.
    pub(super) fn destructuring_names(&mut self) {
        self.newlines.push(false);
        self.expect(Kind::LPar);
        while !matches!(self.current(), Kind::RPar | Kind::Eof) {
            let mark = self.mark();
            self.modifier_list(&[Kind::Comma, Kind::RPar, Kind::Colon, Kind::Assign]);
            self.expect(Kind::Identifier);
            if self.accept(Kind::Colon) {
                self.type_reference();
            }
            self.done(mark, Kind::DestructuringDeclarationEntry);
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::RPar);
        self.newlines.pop();
    }

    fn accessors(&mut self) {
        let has_semicolon = self.accept(Kind::Semicolon);
        if has_semicolon && self.has_newline_before() {
            return;
        }
        while self.accessor() {}
        if self.is_at_line_end() || self.is_at(Kind::RBrace) {
            self.accept(Kind::Semicolon);
        } else if !self.is_after_semicolon() {
            self.fail();
        }
    }

    fn is_after_semicolon(&self) -> bool {
        self.position
            .checked_sub(1)
            .and_then(|before| self.tokens.get(before))
            .is_some_and(|token| token.kind == Kind::Semicolon)
    }

    fn accessor(&mut self) -> bool {
        let start = self.checkpoint();
        let mark = self.mark();
        self.modifier_list(&[]);
        let is_field = self.is_at_word("field");
        if !is_field && !self.is_at_word("get") && !self.is_at_word("set") {
            self.restore(&start);
            return false;
        }
        self.bump_as(Kind::SoftKeyword);
        if !is_field && self.is_at(Kind::LPar) {
            self.parameter_list(Self::value_parameter);
        }
        if self.accept(Kind::Colon) {
            self.type_reference();
        }
        self.function_body();
        let kind = if is_field {
            Kind::BackingField
        } else {
            Kind::PropertyAccessor
        };
        self.done_bound(mark, kind, Binding::Commented);
        true
    }

    /// `{ statements }`.
    pub(super) fn block(&mut self) {
        let mark = self.mark();
        self.newlines.push(true);
        self.expect(Kind::LBrace);
        self.statements(false);
        self.expect(Kind::RBrace);
        self.newlines.pop();
        self.done(mark, Kind::Block);
    }
}
