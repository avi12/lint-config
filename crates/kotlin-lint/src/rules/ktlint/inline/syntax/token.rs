//! The tokens a Kotlin file is made of, nothing left out: spaces and comments are tokens too.

/// What a token is; symbols and keywords are told apart by their text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::rules::ktlint::inline) enum Kind {
    /// The empty token before the first and after the last one.
    Edge,
    /// A run of spaces and line breaks.
    Space,
    /// `// ...`
    LineComment,
    /// `/* ... */`
    BlockComment,
    /// `/** ... */`
    DocComment,
    /// A name, a soft keyword included.
    Word,
    /// A hard keyword.
    Keyword,
    /// The `@name` of `return@name` or `this@name`.
    LabelReference,
    /// A number or a character.
    Literal,
    /// An operator or a punctuation mark.
    Symbol,
    /// The quote (one or three) that opens a string.
    OpenQuote,
    /// The quote that closes a string.
    CloseQuote,
    /// Plain text of a string.
    Text,
    /// An escape such as `\n` in a string.
    Escape,
    /// `$name` in a string.
    ShortTemplate,
    /// The `${` of a string.
    TemplateStart,
    /// The `}` that ends a `${`.
    TemplateEnd,
}

/// One token: its kind and where it lies in the text.
#[derive(Clone, Copy, Debug)]
pub(in crate::rules::ktlint::inline) struct Token {
    /// What it is.
    pub(in crate::rules::ktlint::inline) kind: Kind,
    /// The byte it starts at.
    pub(in crate::rules::ktlint::inline) start: usize,
    /// The byte after it.
    pub(in crate::rules::ktlint::inline) end: usize,
    /// Whether it lies in a string, the code of a template included.
    pub(in crate::rules::ktlint::inline) is_in_string: bool,
}

/// The words no name may be.
pub(super) const HARD_KEYWORDS: [&str; 29] = [
    "as",
    "break",
    "class",
    "continue",
    "do",
    "else",
    "false",
    "for",
    "fun",
    "if",
    "in",
    "interface",
    "is",
    "null",
    "object",
    "package",
    "return",
    "super",
    "this",
    "throw",
    "true",
    "try",
    "typealias",
    "typeof",
    "val",
    "var",
    "when",
    "while",
    "import",
];

/// The symbols of more than one character, longest first.
pub(super) const LONG_SYMBOLS: [&str; 26] = [
    "===", "!==", "..<", "as?", "!is", "!in", "&&", "||", "==", "!=", "<=", ">=", "->", "=>", "++",
    "--", "+=", "-=", "*=", "/=", "%=", "..", "?.", "?:", "!!", "::",
];
