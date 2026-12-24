//! Modifiers, annotations and context receivers.

use super::super::kind::Kind;
use super::Parser;

/// The words that are modifiers of a declaration; `in` and `fun interface` are looked at apart.
const DECLARATION_WORDS: [&str; 32] = [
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
    "header",
    "impl",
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

const ANNOTATION_TARGETS: [&str; 10] = [
    "all", "file", "field", "get", "set", "property", "receiver", "param", "setparam", "delegate",
];

/// Which words are modifiers.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Words {
    Declaration,
    /// `suspend` before a type.
    Type,
    /// `in` and `out`.
    TypeArgument,
    /// Those of a parameter of a function type.
    TypeParameter,
    /// None: only annotations.
    Nothing,
}

/// Where annotations stand, which says whether the parentheses after one are its arguments.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum AnnotationPlace {
    Declaration,
    /// Before a type: `@Composable () -> Unit`.
    Type,
    /// As `Type`, when the parentheses turned out to be the type's own.
    TypeWithSpace,
    /// Not allowed.
    Nowhere,
}

/// What the modifiers of a declaration say about how to parse it.
#[derive(Clone, Copy, Default)]
pub(super) struct Modifiers {
    pub(super) is_enum: bool,
    pub(super) is_companion: bool,
}

impl Parser<'_> {
    /// The modifiers and annotations here; a word followed by one of `names_before` is a name instead.
    pub(super) fn modifiers(
        &mut self,
        words: Words,
        place: AnnotationPlace,
        names_before: &[Kind],
    ) -> Modifiers {
        let list = self.mark();
        let mut found = Modifiers::default();
        let mut place = place;
        while !self.is_end() {
            let has_context = words == Words::Declaration && self.at_word("context");
            if self.is_at(Kind::AtSign) && place != AnnotationPlace::Nowhere {
                let mark = self.mark();
                let is_whole = self.annotation_or_list(place);
                if !is_whole && place == AnnotationPlace::Type {
                    self.undo(mark);
                    place = AnnotationPlace::TypeWithSpace;
                }
            } else if has_context && self.ahead(1) == Kind::LeftParen {
                self.context_receivers(false);
            } else if self.is_modifier(words, names_before) {
                found.is_enum |= self.at_word("enum");
                found.is_companion |= self.at_word("companion");
                self.advance();
            } else {
                break;
            }
        }
        if self.has_moved(list) {
            self.close(list, Kind::ModifierList);
        }
        found
    }

    /// The modifiers of a declaration that needs a name after them.
    pub(super) fn declaration_modifiers(&mut self) -> Modifiers {
        self.modifiers(Words::Declaration, AnnotationPlace::Declaration, &[])
    }

    fn is_modifier(&self, words: Words, names_before: &[Kind]) -> bool {
        let is_in = self.is_at(Kind::InWord);
        let is_any_of =
            |list: &[&str]| self.is_at(Kind::Name) && list.contains(&self.text_at(self.position));
        let next = self.ahead(1);
        let is_word = match words {
            Words::Declaration => {
                let is_fun_interface = self.is_at(Kind::FunWord) && next == Kind::InterfaceWord;
                is_fun_interface || is_in || is_any_of(&DECLARATION_WORDS)
            }
            Words::Type => is_any_of(&["suspend"]),
            Words::TypeArgument => is_in || is_any_of(&["out"]),
            Words::TypeParameter => is_any_of(&["out", "vararg"]),
            Words::Nothing => false,
        };
        is_word && next != Kind::End && !names_before.contains(&next)
    }

    /// `context(…)` before a declaration or, with `is_type`, a function type.
    pub(super) fn context_receivers(&mut self, is_type: bool) {
        let list = self.mark();
        self.advance();
        self.comma_list(|parser| {
            if parser.try_parameter() {
                return;
            }
            let mark = parser.mark();
            if !is_type && parser.is_label() {
                parser.label();
            }
            parser.type_reference();
            parser.close(mark, Kind::Element);
        });
        self.close(list, Kind::ContextReceiverList);
    }

    /// The annotations here: whether there are any.
    pub(super) fn annotations(&mut self) -> bool {
        let start = self.mark();
        while self.is_at(Kind::AtSign) {
            self.annotation_or_list(AnnotationPlace::Declaration);
        }
        self.has_moved(start)
    }

    /// The `@file:` annotations before the package.
    pub(super) fn file_annotations(&mut self) {
        let list = self.mark();
        while self.is_at(Kind::AtSign) && self.is_target(self.position + 1, &["file"]) {
            self.annotation_or_list(AnnotationPlace::Declaration);
        }
        if self.has_moved(list) {
            self.close(list, Kind::Element);
        }
    }

    fn is_target(&self, index: usize, targets: &[&str]) -> bool {
        self.kind_at(index + 1) == Kind::Colon && targets.contains(&self.text_at(index))
    }

    /// `@Name(…)` or `@target:[A B]`: whether it is complete, which only one before a type may not be.
    fn annotation_or_list(&mut self, place: AnnotationPlace) -> bool {
        let mark = self.mark();
        self.advance();
        if self.is_target(self.position, &ANNOTATION_TARGETS) {
            let target = self.mark();
            self.advance();
            self.close(target, Kind::Element);
            self.advance();
        }
        if !self.is_at(Kind::LeftBracket) {
            let is_whole = self.annotation_call(place);
            self.close(mark, Kind::AnnotationEntry);
            return is_whole;
        }
        self.bracketed(false, |parser| {
            parser.advance();
            while parser.is_at(Kind::Name) {
                let entry = parser.mark();
                parser.annotation_call(AnnotationPlace::Declaration);
                parser.close(entry, Kind::AnnotationEntry);
            }
            parser.expect(Kind::RightBracket);
        });
        self.close(mark, Kind::AnnotationList);
        true
    }

    fn annotation_call(&mut self, place: AnnotationPlace) -> bool {
        let callee = self.mark();
        self.user_type();
        self.close(callee, Kind::TypeReference);
        self.close(callee, Kind::Element);
        let is_type_ahead =
            place == AnnotationPlace::TypeWithSpace && !self.is_touching(self.position);
        if !self.is_at(Kind::LeftParen) || is_type_ahead {
            return true;
        }
        self.value_arguments();
        place != AnnotationPlace::Type || !(self.has_failed || self.is_at(Kind::Arrow))
    }
}
