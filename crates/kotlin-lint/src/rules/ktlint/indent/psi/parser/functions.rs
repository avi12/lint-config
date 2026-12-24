//! Functions, parameters, properties and their accessors.

use super::super::kind::Kind;
use super::modifiers::{AnnotationPlace, Words};
use super::{Binding, Item, Mark, Parser};

/// The accessors of a property, each allowed once.
const ACCESSORS: [&str; 3] = ["get", "set", "field"];

/// What follows the name of a parameter called like a modifier.
const AFTER_PARAMETER_NAME: [Kind; 4] = [Kind::Comma, Kind::Colon, Kind::Assign, Kind::RightParen];

/// Tokens no receiver type goes past.
const AFTER_RECEIVER: [Kind; 13] = [
    Kind::Assign,
    Kind::Colon,
    Kind::LeftBrace,
    Kind::RightBrace,
    Kind::LeftParen,
    Kind::TypeAliasWord,
    Kind::InterfaceWord,
    Kind::ClassWord,
    Kind::ObjectWord,
    Kind::FunWord,
    Kind::ValWord,
    Kind::VarWord,
    Kind::PackageWord,
];

impl Parser<'_> {
    /// A function from `fun` on. With `is_anonymous`, a named one is a declaration and not parsed: `false`.
    pub(super) fn function(&mut self, is_anonymous: bool) -> bool {
        self.advance();
        self.type_parameters();
        let is_other = self.unjoined(|parser| {
            parser.receiver_type();
            let is_named = parser.is_at(Kind::Name);
            if is_named && !is_anonymous {
                parser.advance();
            }
            is_named && is_anonymous
        });
        if is_other {
            return false;
        }
        self.type_parameters();
        self.value_parameters(false, false);
        if self.eat(Kind::Colon) {
            self.type_reference();
        }
        self.type_constraints();
        if !self.eat(Kind::Semicolon) {
            self.function_body();
        }
        true
    }

    fn function_body(&mut self) {
        if self.is_at(Kind::LeftBrace) {
            self.block();
        } else if self.eat(Kind::Assign) {
            self.expression();
            self.eat(Kind::Semicolon);
        }
    }

    /// The type before the `.name` of an extension, if there is one.
    fn receiver_type(&mut self) {
        let mark = self.mark();
        self.annotations();
        let dot = self.receiver_dot();
        self.undo(mark);
        let Some(dot) = dot else {
            return;
        };
        let limit = std::mem::replace(&mut self.limit, dot);
        self.type_reference_with(false);
        self.limit = limit;
        self.expect(Kind::Dot);
    }

    /// The dot between a receiver type and the name: the first after a `(…)` type, else the last before the name.
    fn receiver_dot(&self) -> Option<usize> {
        let is_after_group = self.is_at(Kind::LeftParen);
        let mut depth = 0_usize;
        let mut last = None;
        for index in self.position..self.limit {
            let kind = self.kind_at(index);
            if depth == 0 && kind == Kind::Dot {
                last = Some(index);
            }
            let is_found = is_after_group && last.is_some();
            if is_found || (depth == 0 && self.is_past_receiver(index, is_after_group)) {
                break;
            }
            match kind {
                Kind::LeftParen | Kind::LessThan | Kind::LeftBrace | Kind::LeftBracket => {
                    depth += 1;
                }
                Kind::RightParen | Kind::GreaterThan | Kind::RightBrace | Kind::RightBracket => {
                    depth = depth.checked_sub(1)?;
                }
                _ => {}
            }
        }
        last
    }

    fn is_past_receiver(&self, index: usize, is_after_group: bool) -> bool {
        let kind = self.kind_at(index);
        if is_after_group {
            return !matches!(kind, Kind::Quest | Kind::LeftParen | Kind::RightParen);
        }
        let goes_on = matches!(
            self.kind_at(index + 1),
            Kind::LessThan | Kind::Dot | Kind::Quest
        );
        let is_name_last = kind == Kind::Name && !goes_on;
        is_name_last || AFTER_RECEIVER.contains(&kind)
    }

    /// The `(…)` of a function, or with `is_type` of a function type, where a parameter may be a type alone.
    pub(super) fn value_parameters(&mut self, is_type: bool, needs_type: bool) {
        let list = self.mark();
        self.comma_list(|parser| {
            if !is_type {
                parser.value_parameter(needs_type);
                return;
            }
            if parser.try_parameter() {
                return;
            }
            let mark = parser.mark();
            parser.modifiers(
                Words::TypeParameter,
                AnnotationPlace::Nowhere,
                &AFTER_PARAMETER_NAME,
            );
            parser.type_reference();
            parser.close_bound(mark, Kind::ValueParameter, Binding::Documented);
        });
        self.close(list, Kind::ValueParameterList);
    }

    /// `(`, what `parse` reads between commas, `)`.
    pub(super) fn comma_list(&mut self, parse: impl Fn(&mut Self)) {
        self.bracketed(false, |parser| {
            parser.expect(Kind::LeftParen);
            while !parser.is_end() && !parser.is_at(Kind::RightParen) {
                parse(parser);
                if !parser.eat(Kind::Comma) {
                    break;
                }
            }
            parser.expect(Kind::RightParen);
        });
    }

    /// Takes a parameter with a name and a type, if there is one here.
    pub(super) fn try_parameter(&mut self) -> bool {
        let mark = self.mark();
        self.value_parameter(true);
        if self.has_failed {
            self.undo(mark);
            return false;
        }
        true
    }

    pub(super) fn value_parameter(&mut self, needs_type: bool) {
        let mark = self.mark();
        self.modifiers(
            Words::Declaration,
            AnnotationPlace::Declaration,
            &AFTER_PARAMETER_NAME,
        );
        self.eat_val_or_var();
        self.expect(Kind::Name);
        if self.eat(Kind::Colon) {
            self.type_reference();
        } else if needs_type {
            self.fail();
        }
        if self.eat(Kind::Assign) {
            self.expression();
        }
        self.close_bound(mark, Kind::ValueParameter, Binding::Documented);
    }

    pub(super) fn eat_val_or_var(&mut self) {
        if matches!(self.kind(), Kind::ValWord | Kind::VarWord) {
            self.advance();
        }
    }

    /// A property from `val` or `var` on; the element it makes.
    pub(super) fn property(&mut self, has_accessors: bool) -> Kind {
        self.advance();
        self.type_parameters();
        let kind = self.unjoined(|parser| {
            parser.receiver_type();
            if parser.is_at(Kind::LeftParen) {
                parser.destructured_names();
                return Kind::Destructuring;
            }
            parser.expect(Kind::Name);
            Kind::Property
        });
        if self.eat(Kind::Colon) {
            self.type_reference();
        }
        self.type_constraints();
        if self.at_word("by") {
            let delegate = self.mark();
            self.advance();
            self.expression();
            self.close(delegate, Kind::Element);
        } else if self.eat(Kind::Assign) {
            self.expression();
        }
        if has_accessors {
            self.accessors();
        }
        kind
    }

    /// `(a, b: Type)` of a destructuring declaration.
    pub(super) fn destructured_names(&mut self) {
        self.comma_list(|parser| {
            let mark = parser.mark();
            parser.typed_name();
            parser.close(mark, Kind::Element);
        });
    }

    fn typed_name(&mut self) {
        self.modifiers(
            Words::Declaration,
            AnnotationPlace::Declaration,
            &AFTER_PARAMETER_NAME,
        );
        self.expect(Kind::Name);
        if self.eat(Kind::Colon) {
            self.type_reference();
        }
    }

    fn accessors(&mut self) {
        let is_ended = self.eat(Kind::Semicolon) && self.has_break_before();
        if is_ended {
            return;
        }
        let mut seen = [false; ACCESSORS.len()];
        while self.accessor(&mut seen) {}
        let is_after_semicolon = matches!(
            self.parts.last(),
            Some(Item::Token {
                kind: Kind::Semicolon,
                ..
            })
        );
        let is_ended =
            self.is_statement_end() || self.is_at(Kind::RightBrace) || is_after_semicolon;
        if !is_ended {
            self.fail();
        }
        self.eat(Kind::Semicolon);
    }

    fn accessor(&mut self, seen: &mut [bool; ACCESSORS.len()]) -> bool {
        let mark = self.mark();
        self.declaration_modifiers();
        let word = ACCESSORS.iter().position(|word| self.at_word(word));
        let slot = word.and_then(|index| seen.get_mut(index));
        let Some(slot) = slot.filter(|is_seen| !**is_seen) else {
            self.undo(mark);
            return false;
        };
        *slot = true;
        let is_field = self.at_word("field");
        self.advance();
        if is_field {
            self.backing_field(mark);
            return true;
        }
        if self.is_at(Kind::LeftParen) {
            self.accessor_parameters();
            if self.eat(Kind::Colon) {
                self.type_reference();
            }
            self.function_body();
        }
        self.close_bound(mark, Kind::PropertyAccessor, Binding::Commented);
        true
    }

    fn backing_field(&mut self, mark: Mark) {
        if self.eat(Kind::Colon) {
            self.type_reference();
        }
        if self.eat(Kind::Assign) {
            self.expression();
            self.eat(Kind::Semicolon);
        }
        self.close_bound(mark, Kind::Element, Binding::Commented);
    }

    fn accessor_parameters(&mut self) {
        let list = self.mark();
        self.comma_list(|parser| {
            let mark = parser.mark();
            parser.typed_name();
            parser.close(mark, Kind::ValueParameter);
        });
        self.close(list, Kind::ValueParameterList);
    }
}
