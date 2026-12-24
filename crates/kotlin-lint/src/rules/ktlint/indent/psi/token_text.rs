//! How the fixed tokens are written.

use super::kind::Kind;

/// Punctuation, longer texts before the ones they start with.
///
/// `?.`, `?:` and `!!` are not here: the parser joins them, because `String?.name` in a type is two tokens.
const PUNCTUATION: [(&str, Kind); 41] = [
    ("===", Kind::Equality),
    ("!==", Kind::Equality),
    ("..<", Kind::Range),
    ("++", Kind::PlusPlus),
    ("--", Kind::MinusMinus),
    ("<=", Kind::Compare),
    (">=", Kind::Compare),
    ("==", Kind::Equality),
    ("!=", Kind::Equality),
    ("&&", Kind::AndAnd),
    ("||", Kind::OrOr),
    ("*=", Kind::OpAssign),
    ("/=", Kind::OpAssign),
    ("%=", Kind::OpAssign),
    ("+=", Kind::OpAssign),
    ("-=", Kind::OpAssign),
    ("->", Kind::Arrow),
    ("..", Kind::Range),
    ("::", Kind::ColonColon),
    ("[", Kind::LeftBracket),
    ("]", Kind::RightBracket),
    ("(", Kind::LeftParen),
    (")", Kind::RightParen),
    (".", Kind::Dot),
    ("*", Kind::Star),
    ("+", Kind::Sign),
    ("-", Kind::Sign),
    ("!", Kind::Excl),
    ("/", Kind::Slash),
    ("%", Kind::Slash),
    ("<", Kind::LessThan),
    (">", Kind::GreaterThan),
    ("?", Kind::Quest),
    (":", Kind::Colon),
    (";", Kind::Semicolon),
    ("=", Kind::Assign),
    (",", Kind::Comma),
    ("&", Kind::And),
    ("@", Kind::AtSign),
    ("#", Kind::Unknown),
    ("|", Kind::Unknown),
];

/// The punctuation `rest` starts with, and its length in bytes.
pub(super) fn punctuation(rest: &str) -> Option<(Kind, usize)> {
    PUNCTUATION
        .iter()
        .find(|(text, _)| rest.starts_with(text))
        .map(|(text, kind)| (*kind, text.len()))
}

/// The hard keyword `word` is, or a plain name.
pub(super) fn word_kind(word: &str) -> Kind {
    match word {
        "as" => Kind::AsWord,
        "break" => Kind::BreakWord,
        "class" => Kind::ClassWord,
        "continue" => Kind::ContinueWord,
        "do" => Kind::DoWord,
        "else" => Kind::ElseWord,
        "false" => Kind::FalseWord,
        "for" => Kind::ForWord,
        "fun" => Kind::FunWord,
        "if" => Kind::IfWord,
        "in" => Kind::InWord,
        "interface" => Kind::InterfaceWord,
        "is" => Kind::IsWord,
        "null" => Kind::NullWord,
        "object" => Kind::ObjectWord,
        "package" => Kind::PackageWord,
        "return" => Kind::ReturnWord,
        "super" => Kind::SuperWord,
        "this" => Kind::ThisWord,
        "throw" => Kind::ThrowWord,
        "true" => Kind::TrueWord,
        "try" => Kind::TryWord,
        "typealias" => Kind::TypeAliasWord,
        "val" => Kind::ValWord,
        "var" => Kind::VarWord,
        "when" => Kind::WhenWord,
        "while" => Kind::WhileWord,
        _ => Kind::Name,
    }
}
