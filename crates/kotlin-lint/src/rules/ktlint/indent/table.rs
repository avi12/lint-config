//! The constructs whose indent follows from their kind alone.

use super::psi::Kind;

/// How the lines of a construct are indented.
#[derive(Clone, Copy)]
pub(super) enum Form {
    /// By one indent.
    Indented,
    /// By one indent, but for the last token, which closes it.
    Hanging,
    /// Not at all.
    Flat,
}

/// A construct: its form up to the first of its parts, and the parts with a form of their own from there on.
pub(super) struct Construct {
    pub(super) form: Form,
    /// From the last to the first, as they stand in the source.
    pub(super) parts: &'static [(Kind, Form)],
}

/// The construct a node of `kind` is, when nothing else has to be known about it.
pub(super) fn construct(kind: Kind) -> Option<Construct> {
    let (form, parts): (Form, &'static [(Kind, Form)]) = match kind {
        Kind::ContextReceiverList
        | Kind::LongEntry
        | Kind::StringTemplate
        | Kind::ValueArgumentList
        | Kind::ValueArgument
        | Kind::Parenthesized
        | Kind::TypeArgumentList
        | Kind::TypeParameterList => (Form::Hanging, &[]),
        Kind::BinaryWithType
        | Kind::UserType
        | Kind::IsExpression
        | Kind::PrefixExpression
        | Kind::PostfixExpression => (Form::Indented, &[]),
        Kind::DelegatedSuperTypeEntry | Kind::AnnotatedExpression | Kind::TypeReference => {
            (Form::Flat, &[])
        }
        Kind::PropertyAccessor | Kind::TypeAlias => (Form::Flat, &[(Kind::Assign, Form::Indented)]),
        Kind::NullableType => (Form::Indented, &[(Kind::RightParen, Form::Flat)]),
        Kind::Destructuring => (Form::Hanging, &[(Kind::Assign, Form::Indented)]),
        Kind::Try => (
            Form::Hanging,
            &[(Kind::Finally, Form::Flat), (Kind::Catch, Form::Flat)],
        ),
        _ => return None,
    };
    Some(Construct { form, parts })
}
