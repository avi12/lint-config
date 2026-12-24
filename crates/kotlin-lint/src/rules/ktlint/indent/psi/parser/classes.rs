//! Files, classes, objects and their members.

use super::super::kind::Kind;
use super::modifiers::{AnnotationPlace, Modifiers, Words};
use super::{Binding, Parser};

/// How the name of an object is treated.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ObjectName {
    Required,
    /// A companion may have one.
    Optional,
    /// An object expression has none.
    Absent,
}

/// Where a declaration stands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Member,
    Local,
    /// The top level of a script: local declarations, whose properties have accessors.
    Script,
}

impl Parser<'_> {
    pub(super) fn file(&mut self, is_script: bool) {
        self.file_annotations();
        if self.is_at(Kind::PackageWord) {
            let package = self.mark();
            self.advance();
            self.qualified_name();
            self.eat(Kind::Semicolon);
            self.close(package, Kind::Element);
        }
        let imports = self.mark();
        while self.at_word("import") {
            self.import();
        }
        if self.has_moved(imports) {
            self.close(imports, Kind::Element);
        }
        if is_script {
            self.statements(Place::Script);
            return;
        }
        while !self.is_end() {
            self.member();
        }
    }

    fn qualified_name(&mut self) {
        let mark = self.mark();
        self.expect(Kind::Name);
        self.close(mark, Kind::Element);
        while self.is_at(Kind::Dot) && self.ahead(1) == Kind::Name {
            self.advance();
            let name = self.mark();
            self.advance();
            self.close(name, Kind::Element);
            self.close(mark, Kind::DotQualified);
        }
    }

    fn import(&mut self) {
        let mark = self.mark();
        self.advance();
        self.qualified_name();
        if self.eat(Kind::Dot) {
            self.expect(Kind::Star);
        }
        if self.is_at(Kind::AsWord) {
            let alias = self.mark();
            self.advance();
            self.expect(Kind::Name);
            self.close(alias, Kind::Element);
        }
        self.eat(Kind::Semicolon);
        self.close_bound(mark, Kind::Element, Binding::Documented);
    }

    /// A member of a class or a file.
    fn member(&mut self) {
        if self.eat(Kind::Semicolon) {
            return;
        }
        let mark = self.mark();
        let modifiers = self.declaration_modifiers();
        let kind = if self.at_word("init") {
            self.advance();
            self.block();
            Some(Kind::Element)
        } else if self.at_word("constructor") {
            self.secondary_constructor();
            Some(Kind::SecondaryConstructor)
        } else {
            self.declaration(modifiers, Place::Member)
        };
        match kind {
            Some(kind) => self.close_bound(mark, kind, Binding::Commented),
            None => self.fail(),
        }
    }

    /// The declaration after its modifiers, if there is one; the element to close it as.
    pub(super) fn declaration(&mut self, modifiers: Modifiers, place: Place) -> Option<Kind> {
        let kind = match self.kind() {
            Kind::ClassWord | Kind::InterfaceWord => {
                self.advance();
                self.expect(Kind::Name);
                self.class_rest(modifiers.is_enum);
                Kind::Class
            }
            Kind::FunWord => {
                self.function(false);
                Kind::Fun
            }
            Kind::ValWord | Kind::VarWord => self.property(place != Place::Local),
            Kind::TypeAliasWord => {
                self.type_alias();
                Kind::TypeAlias
            }
            Kind::ObjectWord => {
                self.object(if modifiers.is_companion {
                    ObjectName::Optional
                } else {
                    ObjectName::Required
                });
                Kind::ObjectDeclaration
            }
            _ => return None,
        };
        Some(kind)
    }

    fn type_alias(&mut self) {
        self.advance();
        self.expect(Kind::Name);
        self.type_parameters();
        self.expect(Kind::Assign);
        self.type_reference();
        self.eat(Kind::Semicolon);
    }

    pub(super) fn object(&mut self, name: ObjectName) {
        self.advance();
        match name {
            ObjectName::Required => self.expect(Kind::Name),
            ObjectName::Optional => {
                self.eat(Kind::Name);
            }
            ObjectName::Absent => {}
        }
        self.class_rest(false);
    }

    /// A class or an object after its name.
    fn class_rest(&mut self, is_enum: bool) {
        self.type_parameters();
        self.primary_constructor();
        if self.eat(Kind::Colon) {
            self.super_types();
        }
        self.type_constraints();
        if self.is_at(Kind::LeftBrace) {
            self.class_body(is_enum);
        }
    }

    fn primary_constructor(&mut self) {
        let mark = self.mark();
        self.declaration_modifiers();
        let is_constructor = self.at_word("constructor");
        if self.has_moved(mark) && !is_constructor {
            // They belong to the next declaration
            self.undo(mark);
            return;
        }
        if is_constructor {
            self.advance_as(Kind::ConstructorWord);
        }
        if self.is_at(Kind::LeftParen) {
            self.value_parameters(false, true);
            self.close(mark, Kind::PrimaryConstructor);
        } else if is_constructor {
            self.fail();
        }
    }

    fn super_types(&mut self) {
        let list = self.mark();
        loop {
            self.super_type();
            if !self.eat(Kind::Comma) {
                break;
            }
        }
        self.close(list, Kind::SuperTypeList);
    }

    fn super_type(&mut self) {
        let entry = self.mark();
        self.type_reference();
        if self.at_word("by") {
            self.advance();
            let before = self.reading.brackets_in_delegate.replace(0);
            self.expression();
            self.reading.brackets_in_delegate = before;
            self.close(entry, Kind::DelegatedSuperTypeEntry);
            return;
        }
        if self.is_at(Kind::LeftParen) {
            self.close(entry, Kind::Element);
            self.value_arguments();
        }
        self.close(entry, Kind::Element);
    }

    fn class_body(&mut self, is_enum: bool) {
        let body = self.mark();
        self.bracketed(true, |parser| {
            parser.advance();
            if is_enum {
                parser.enum_entries();
            }
            while !parser.is_end() && !parser.is_at(Kind::RightBrace) {
                parser.member();
            }
            parser.expect(Kind::RightBrace);
        });
        self.close(body, Kind::Element);
    }

    fn enum_entries(&mut self) {
        while !self.is_end() && !self.is_at(Kind::RightBrace) {
            let mark = self.mark();
            self.modifiers(
                Words::Declaration,
                AnnotationPlace::Declaration,
                &[Kind::Comma, Kind::Semicolon, Kind::RightBrace],
            );
            let is_member = self.at_word("constructor") || self.at_word("init");
            if is_member || !self.is_at(Kind::Name) {
                self.undo(mark);
                self.eat(Kind::Semicolon);
                return;
            }
            self.advance();
            if self.is_at(Kind::LeftParen) {
                let initializer = self.mark();
                self.value_arguments();
                self.close(initializer, Kind::Element);
                self.close(initializer, Kind::Element);
            }
            if self.is_at(Kind::LeftBrace) {
                self.class_body(false);
            }
            let has_comma = self.eat(Kind::Comma);
            let is_last = self.eat(Kind::Semicolon) || !has_comma;
            self.close_bound(mark, Kind::Element, Binding::Commented);
            if is_last {
                return;
            }
        }
    }

    fn secondary_constructor(&mut self) {
        self.advance_as(Kind::ConstructorWord);
        self.value_parameters(false, true);
        if self.eat(Kind::Colon) {
            self.constructor_call();
        } else {
            // The element is there, empty, for a constructor that calls none
            let call = self.mark();
            self.close_bound(call, Kind::Element, Binding::Tied);
            self.close_bound(call, Kind::DelegationCall, Binding::Tied);
        }
        if self.is_at(Kind::LeftBrace) {
            self.block();
        }
    }
    /// `this(…)` or `super(…)`.
    fn constructor_call(&mut self) {
        let call = self.mark();
        let is_known = matches!(self.kind(), Kind::ThisWord | Kind::SuperWord);
        if !is_known {
            self.fail();
        }
        self.advance();
        self.close(call, Kind::Element);
        self.value_arguments();
        self.close(call, Kind::DelegationCall);
    }
}
