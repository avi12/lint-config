//! Modifiers and annotations.

use super::{Kind, Parser};

/// Every word that can stand before a declaration, a parameter or a type parameter.
const MODIFIERS: [&str; 30] = [
    "abstract",
    "actual",
    "annotation",
    "companion",
    "const",
    "crossinline",
    "data",
    "enum",
    "expect",
    "external",
    "final",
    "infix",
    "inline",
    "inner",
    "internal",
    "lateinit",
    "noinline",
    "open",
    "operator",
    "out",
    "override",
    "private",
    "protected",
    "public",
    "reified",
    "sealed",
    "suspend",
    "tailrec",
    "value",
    "vararg",
];

/// What an annotation can be aimed at.
const ANNOTATION_TARGETS: [&str; 10] = [
    "file", "field", "property", "get", "set", "receiver", "param", "setparam", "delegate", "all",
];

/// The modifiers of a declaration that change how the rest is read.
#[derive(Clone, Copy, Default)]
pub(super) struct Modifiers {
    pub(super) is_empty: bool,
    pub(super) is_enum: bool,
    pub(super) is_companion: bool,
}

impl Parser<'_> {
    /// Whether the current token is a modifier word (a name too, until something follows it).
    pub(super) fn is_at_modifier(&self) -> bool {
        let is_fun_interface =
            self.is_at(Kind::FunKeyword) && self.ahead(1) == Kind::InterfaceKeyword;
        is_fun_interface || self.is_at(Kind::InKeyword) || MODIFIERS.contains(&self.word_ahead(0))
    }

    /// Modifiers and annotations as one node; a word right before one of `names_before` is a name.
    pub(super) fn modifier_list(&mut self, names_before: &[Kind]) -> Modifiers {
        let mark = self.mark();
        let mut found = Modifiers {
            is_empty: true,
            ..Modifiers::default()
        };
        loop {
            let next = self.ahead(1);
            if self.is_at(Kind::AtSign) {
                self.annotation_or_list(false);
            } else if self.is_at_word("context") && next == Kind::LPar {
                self.context_receivers();
            } else if self.is_at_modifier() && next != Kind::Eof && !names_before.contains(&next) {
                found.is_enum |= self.is_at_word("enum");
                found.is_companion |= self.is_at_word("companion");
                self.bump_as(Kind::Modifier);
            } else {
                break;
            }
            found.is_empty = false;
        }
        self.done(mark, Kind::ModifierList);
        found
    }

    fn context_receivers(&mut self) {
        let mark = self.mark();
        self.bump_as(Kind::SoftKeyword);
        self.newlines.push(false);
        self.bump();
        while !matches!(self.current(), Kind::RPar | Kind::Eof) {
            let receiver = self.mark();
            if self.ahead(1) == Kind::Colon {
                self.value_parameter();
            } else {
                self.type_reference();
                self.done(receiver, Kind::ContextReceiver);
            }
            if !self.accept(Kind::Comma) {
                break;
            }
        }
        self.expect(Kind::RPar);
        self.newlines.pop();
        self.done(mark, Kind::ContextReceiverList);
    }

    /// All annotations here; whether there was one.
    pub(super) fn annotations(&mut self) -> bool {
        let has_any = self.is_at(Kind::AtSign);
        while self.is_at(Kind::AtSign) {
            self.annotation_or_list(false);
        }
        has_any
    }

    pub(super) fn is_at_file_annotation(&self) -> bool {
        let is_file = self.is_at(Kind::AtSign) && self.word_ahead(1) == "file";
        is_file && self.ahead(2) == Kind::Colon
    }

    /// `@Name(..)`, or `@[A B]`; in front of a type, parentheses may be the type's.
    pub(super) fn annotation_or_list(&mut self, is_type: bool) {
        // Nothing may stand between `@` and what it marks
        let trivia_before = |ahead| self.token(ahead).map(|token| token.trivia_end);
        if trivia_before(0) != trivia_before(1) {
            self.fail();
        }
        let is_targeted = self.ahead(2) == Kind::Colon;
        let opens = self.ahead(if is_targeted { 3 } else { 1 });
        if opens != Kind::LBracket {
            self.annotation(is_type);
            return;
        }
        let mark = self.mark();
        self.newlines.push(false);
        self.bump();
        self.annotation_target();
        self.bump();
        while self.is_at(Kind::Identifier) {
            self.annotation(false);
        }
        self.expect(Kind::RBracket);
        self.newlines.pop();
        self.done(mark, Kind::Annotation);
    }

    fn annotation_target(&mut self) {
        if self.ahead(1) != Kind::Colon {
            return;
        }
        if !ANNOTATION_TARGETS.contains(&self.word_ahead(0)) {
            self.fail();
            return;
        }
        let mark = self.mark();
        self.bump_as(Kind::SoftKeyword);
        self.done(mark, Kind::AnnotationTarget);
        self.bump();
    }

    fn annotation(&mut self, is_type: bool) {
        let mark = self.mark();
        if self.accept(Kind::AtSign) {
            self.annotation_target();
        }
        let callee = self.mark();
        self.user_type();
        self.done(callee, Kind::TypeReference);
        self.done(callee, Kind::ConstructorCallee);
        if self.is_at(Kind::OpenAngle) && !self.type_arguments() {
            self.fail();
        }
        if self.is_at(Kind::LPar) {
            let before = self.checkpoint();
            self.value_arguments();
            // `@Composable (Int) -> Unit`: the parentheses are the type's, not the annotation's
            if is_type && (self.has_failed || self.is_at(Kind::Arrow)) {
                self.restore(&before);
            }
        }
        self.done(mark, Kind::AnnotationEntry);
    }
}
