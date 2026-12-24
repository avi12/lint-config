//! The part a bracket or a colon plays, where its text alone does not say it.

/// What a `{ ... }` of statements belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::rules::ktlint::inline) enum BlockOwner {
    /// A function, a constructor, an accessor or an `init`.
    Declaration,
    /// The first branch of an `if`.
    Then,
    /// The `else` branch.
    Else,
    /// A loop or a `when` branch.
    Other,
    /// `try`.
    Try,
    /// `catch`.
    Catch,
    /// `finally`.
    Finally,
}

/// What a type parameter list belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::rules::ktlint::inline) enum TypeParameterOwner {
    /// A class or an interface.
    Class,
    /// A `typealias`.
    TypeAlias,
    /// A function.
    Function,
    /// A property.
    Property,
}

/// The part a token plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::rules::ktlint::inline) enum Role {
    /// Nothing its text does not say.
    #[default]
    Plain,
    /// `{` of a lambda.
    Lambda,
    /// `{` of statements.
    Block(BlockOwner),
    /// `{` of a class or an enum entry.
    ClassBody,
    /// `{` of an enum class.
    EnumBody,
    /// `{` of a `when`.
    WhenBody,
    /// `(` of the arguments of a call.
    Arguments,
    /// `(` of the arguments of an annotation.
    AnnotationArguments,
    /// `(` of the arguments a base class gets.
    SuperArguments,
    /// `(` of declared parameters.
    Parameters,
    /// `(` of a primary constructor behind the word `constructor`.
    KeywordParameters,
    /// `(` of a function type's parameters.
    TypeParametersOfFunction,
    /// `(` of a condition: `if`.
    IfCondition,
    /// `(` of another control structure's head.
    Condition,
    /// `(` around several names of a destructuring declaration.
    Destructuring,
    /// `(` around an expression or a type.
    Group,
    /// `:` that wants a space on both sides.
    SpacedColon,
    /// `:` behind the target of an annotation.
    TargetColon,
    /// `<` of type parameters.
    TypeParameters(TypeParameterOwner),
    /// `<` of type arguments in an expression.
    CallTypeArguments,
    /// `<` of type arguments in a type.
    TypeArguments,
    /// `<` of `super<Base>`.
    SuperQualifier,
    /// The `?.` of `String?.length()`: a `?` and a dot, not a safe call.
    NullableDot,
    /// `catch` or `finally`.
    Clause,
    /// `get` or `set` of a property.
    Accessor,
    /// A name between two operands: `to`.
    Infix,
    /// An operator in front of its operand.
    Prefix,
}

impl Role {
    /// Whether this is the `<` of type parameters or type arguments.
    pub(in crate::rules::ktlint::inline) fn is_type_list(self) -> bool {
        matches!(
            self,
            Self::TypeParameters(_) | Self::TypeArguments | Self::CallTypeArguments
        )
    }
}
