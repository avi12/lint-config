//! Classes, objects and what stands in their bodies.

use super::super::build::Binding;
use super::modifiers::Modifiers;
use super::{Kind, Parser};

impl Parser<'_> {
    /// A class or an interface after its modifiers.
    fn class(&mut self, is_enum: bool) {
        self.bump();
        self.expect(Kind::Identifier);
        self.class_rest(is_enum);
    }

    /// An object after its modifiers.
    fn object(&mut self, can_be_nameless: bool) {
        self.bump();
        if !can_be_nameless || self.is_at(Kind::Identifier) {
            self.expect(Kind::Identifier);
        }
        self.class_rest(false);
    }

    /// `object : Type { }` as an expression.
    pub(super) fn object_literal(&mut self) {
        let mark = self.mark();
        self.bump();
        self.class_rest(false);
        self.done(mark, Kind::ObjectDeclaration);
        self.done(mark, Kind::ObjectLiteral);
    }

    fn class_rest(&mut self, is_enum: bool) {
        self.type_parameters();
        let start = self.checkpoint();
        let mark = self.mark();
        let has_modifiers = !self.modifier_list(&[]).is_empty;
        let is_constructor = self.is_at_word("constructor");
        let goes_on =
            is_constructor || matches!(self.current(), Kind::LPar | Kind::LBrace | Kind::Colon);
        if has_modifiers && !goes_on {
            // They belong to the next declaration
            self.restore(&start);
            return;
        }
        if is_constructor {
            self.bump_as(Kind::ConstructorKeyword);
        }
        if self.is_at(Kind::LPar) {
            self.parameter_list(Self::value_parameter);
            self.done(mark, Kind::PrimaryConstructor);
        } else if has_modifiers || is_constructor {
            self.fail();
        }
        if self.accept(Kind::Colon) {
            self.super_types();
        }
        self.type_constraints();
        if self.is_at(Kind::LBrace) {
            self.class_body(is_enum);
        }
    }

    fn super_types(&mut self) {
        let mark = self.mark();
        loop {
            self.super_type();
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.done(mark, Kind::SuperTypeList);
    }

    fn super_type(&mut self) {
        let mark = self.mark();
        self.type_reference();
        if self.is_at_word("by") {
            self.bump_as(Kind::SoftKeyword);
            let outer = self.by_clause.replace(self.newlines.len());
            self.expression();
            self.by_clause = outer;
            self.done(mark, Kind::DelegatedSuperTypeEntry);
        } else if self.is_at(Kind::LPar) {
            self.done(mark, Kind::ConstructorCallee);
            self.value_arguments();
            self.done(mark, Kind::SuperTypeCallEntry);
        } else {
            self.done(mark, Kind::SuperTypeEntry);
        }
    }

    fn class_body(&mut self, is_enum: bool) {
        let mark = self.mark();
        self.newlines.push(true);
        self.bump();
        if is_enum && !self.enum_entries() && !self.is_at(Kind::RBrace) {
            self.fail();
        }
        while !matches!(self.current(), Kind::RBrace | Kind::Eof) {
            self.member();
        }
        self.expect(Kind::RBrace);
        self.newlines.pop();
        self.done(mark, Kind::ClassBody);
    }

    /// The entries of an enum; whether a `;` closed them.
    fn enum_entries(&mut self) -> bool {
        while !matches!(self.current(), Kind::RBrace | Kind::Eof) {
            let start = self.checkpoint();
            let mark = self.mark();
            self.modifier_list(&[Kind::Comma, Kind::Semicolon, Kind::RBrace]);
            let is_member = self.is_at_word("constructor") || self.is_at_word("init");
            if is_member || !self.is_at(Kind::Identifier) {
                self.restore(&start);
                return self.accept(Kind::Semicolon);
            }
            self.bump();
            if self.is_at(Kind::LPar) {
                let call = self.mark();
                self.value_arguments();
                self.done(call, Kind::SuperTypeCallEntry);
                self.done(call, Kind::InitializerList);
            }
            if self.is_at(Kind::LBrace) {
                self.class_body(false);
            }
            let has_comma = self.accept(Kind::Comma);
            let has_semicolon = self.accept(Kind::Semicolon);
            self.done_bound(mark, Kind::EnumEntry, Binding::Commented);
            if has_semicolon || !has_comma {
                return has_semicolon;
            }
        }
        false
    }

    fn member(&mut self) {
        if self.accept(Kind::Semicolon) {
            return;
        }
        let mark = self.mark();
        let modifiers = self.modifier_list(&[]);
        let kind = self
            .declaration(modifiers, true)
            .or_else(|| self.class_only_member());
        match kind {
            Some(Kind::DestructuringDeclaration) | None => self.fail(),
            Some(kind) => self.done_bound(mark, kind, Binding::Commented),
        }
    }

    fn class_only_member(&mut self) -> Option<Kind> {
        if self.is_at_word("init") {
            self.bump_as(Kind::SoftKeyword);
            self.block();
            return Some(Kind::ClassInitializer);
        }
        if !self.is_at_word("constructor") {
            return None;
        }
        self.bump_as(Kind::ConstructorKeyword);
        self.parameter_list(Self::value_parameter);
        if self.accept(Kind::Colon) {
            let call = self.mark();
            if !matches!(self.current(), Kind::ThisKeyword | Kind::SuperKeyword) {
                self.fail();
            }
            self.bump();
            self.done(call, Kind::ConstructorDelegationReference);
            self.value_arguments();
            self.done(call, Kind::ConstructorDelegationCall);
        }
        if self.is_at(Kind::LBrace) {
            self.block();
        }
        Some(Kind::SecondaryConstructor)
    }

    /// The declaration that starts at the current keyword, after its `modifiers`.
    pub(super) fn declaration(
        &mut self,
        modifiers: Modifiers,
        has_accessors: bool,
    ) -> Option<Kind> {
        match self.current() {
            Kind::ClassKeyword | Kind::InterfaceKeyword => {
                self.class(modifiers.is_enum);
                Some(Kind::Class)
            }
            Kind::FunKeyword => {
                self.function();
                Some(Kind::Fun)
            }
            Kind::ValKeyword | Kind::VarKeyword => Some(self.property(has_accessors)),
            Kind::TypeAliasKeyword => {
                self.type_alias();
                Some(Kind::TypeAlias)
            }
            Kind::ObjectKeyword => {
                self.object(modifiers.is_companion);
                Some(Kind::ObjectDeclaration)
            }
            _ => None,
        }
    }
}
