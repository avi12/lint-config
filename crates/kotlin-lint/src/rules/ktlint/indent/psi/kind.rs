//! The names of tokens and elements.

/// What a token or an element is, after the compiler's element types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::rules::ktlint::indent) enum Kind {
    // Tokens nothing is parsed from
    Space,
    LineComment,
    BlockComment,
    DocComment,
    DocStart,
    DocText,
    DocEnd,
    // Keywords
    AsWord,
    AsSafe,
    BreakWord,
    ClassWord,
    ConstructorWord,
    ContinueWord,
    DoWord,
    ElseWord,
    FalseWord,
    ForWord,
    FunWord,
    IfWord,
    InWord,
    InterfaceWord,
    IsWord,
    NotIn,
    NotIs,
    NullWord,
    ObjectWord,
    PackageWord,
    ReturnWord,
    SuperWord,
    ThisWord,
    ThrowWord,
    TrueWord,
    TryWord,
    TypeAliasWord,
    ValWord,
    VarWord,
    WhenWord,
    WhereWord,
    WhileWord,
    // Names and literals
    Name,
    Number,
    Character,
    QuotePrefix,
    OpenQuote,
    CloseQuote,
    StringPart,
    Escape,
    ShortEntryStart,
    LongEntryStart,
    LongEntryEnd,
    // Punctuation
    And,
    AndAnd,
    Arrow,
    AtSign,
    Colon,
    ColonColon,
    Comma,
    Compare,
    Dot,
    Elvis,
    Assign,
    Equality,
    Excl,
    ExclExcl,
    GreaterThan,
    LessThan,
    LeftBrace,
    LeftBracket,
    LeftParen,
    MinusMinus,
    OpAssign,
    OrOr,
    PlusPlus,
    Quest,
    Range,
    RightBrace,
    RightBracket,
    RightParen,
    SafeDot,
    Semicolon,
    Sign,
    Slash,
    Star,
    Unknown,
    /// Past the last token.
    End,
    // Elements the indentation rule names
    AnnotatedExpression,
    AnnotationEntry,
    AnnotationList,
    ArrayAccess,
    BinaryExpression,
    BinaryWithType,
    Block,
    Body,
    CallExpression,
    Catch,
    Class,
    Condition,
    ContextReceiverList,
    DelegatedSuperTypeEntry,
    DelegationCall,
    Destructuring,
    DotQualified,
    Else,
    File,
    Finally,
    For,
    Fun,
    FunctionLiteral,
    IfExpression,
    IsExpression,
    KDoc,
    LiteralEntry,
    LongEntry,
    ModifierList,
    NullableType,
    ObjectDeclaration,
    OperationReference,
    Parenthesized,
    PostfixExpression,
    PrefixExpression,
    PrimaryConstructor,
    Property,
    PropertyAccessor,
    SafeAccess,
    SecondaryConstructor,
    StringTemplate,
    SuperTypeList,
    Then,
    Try,
    TypeAlias,
    TypeArgumentList,
    TypeConstraintList,
    TypeParameterList,
    TypeReference,
    UserType,
    ValueArgument,
    ValueArgumentList,
    ValueParameter,
    ValueParameterList,
    When,
    WhenEntry,
    While,
    /// Any other element.
    Element,
}

impl Kind {
    /// Whether the token is white space or a comment, which the parser steps over.
    pub(super) fn is_trivia(self) -> bool {
        matches!(
            self,
            Self::Space | Self::LineComment | Self::BlockComment | Self::DocComment
        )
    }

    /// Whether the node is a comment or a piece of one.
    pub(in crate::rules::ktlint::indent) fn is_comment(self) -> bool {
        matches!(
            self,
            Self::LineComment
                | Self::BlockComment
                | Self::DocComment
                | Self::KDoc
                | Self::DocStart
                | Self::DocText
                | Self::DocEnd
        )
    }

    /// Whether an expression can start with the token.
    pub(super) fn starts_expression(self) -> bool {
        matches!(
            self,
            Self::Sign
                | Self::MinusMinus
                | Self::PlusPlus
                | Self::Excl
                | Self::ExclExcl
                | Self::ColonColon
                | Self::LeftParen
                | Self::TrueWord
                | Self::FalseWord
                | Self::QuotePrefix
                | Self::OpenQuote
                | Self::Number
                | Self::Character
                | Self::NullWord
                | Self::LeftBrace
                | Self::FunWord
                | Self::ThisWord
                | Self::SuperWord
                | Self::IfWord
                | Self::WhenWord
                | Self::TryWord
                | Self::ObjectWord
                | Self::ThrowWord
                | Self::ReturnWord
                | Self::ContinueWord
                | Self::BreakWord
                | Self::ForWord
                | Self::WhileWord
                | Self::DoWord
                | Self::Name
                | Self::AtSign
                | Self::LeftBracket
        )
    }

    /// Whether a statement can start with the token.
    pub(super) fn starts_statement(self) -> bool {
        self.starts_expression()
            || matches!(
                self,
                Self::ValWord
                    | Self::VarWord
                    | Self::InterfaceWord
                    | Self::ClassWord
                    | Self::TypeAliasWord
            )
    }
}
