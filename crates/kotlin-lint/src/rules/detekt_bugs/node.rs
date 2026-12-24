//! Reading the compiler-shaped tree: the few shapes these rules ask about.

use crate::rules::psi::{Kind, Psi};

/// The children that are neither comments nor white space.
pub(super) fn code(node: Psi<'_>) -> impl Iterator<Item = Psi<'_>> {
    node.children().filter(|child| child.is_code())
}

/// The first code child: the left operand, the receiver.
pub(super) fn first(node: Psi<'_>) -> Option<Psi<'_>> {
    code(node).next()
}

/// The last code child: the right operand, the selector.
pub(super) fn last(node: Psi<'_>) -> Option<Psi<'_>> {
    code(node).last()
}

/// The token of an operator node (`===`, `as?`, `!!`, ...).
pub(super) fn operator(node: Psi<'_>) -> Option<Kind> {
    node.child(Kind::OperationReference)
        .and_then(first)
        .map(Psi::kind)
}

/// The name a declaration or a reference spells, without backticks.
pub(super) fn name_of(node: Psi<'_>) -> Option<&str> {
    node.child(Kind::Identifier)
        .map(|identifier| identifier.text().trim_matches('`'))
}

/// What stands inside any number of parentheses.
pub(super) fn unwrapped(node: Psi<'_>) -> Psi<'_> {
    let mut current = node;
    while current.kind() == Kind::Parenthesized {
        let inside = code(current).find(|child| !matches!(child.kind(), Kind::LPar | Kind::RPar));
        let Some(inner) = inside else {
            break;
        };
        current = inner;
    }
    current
}

/// The name a call spells as its callee, when it is a plain name.
pub(super) fn callee(call: Psi<'_>) -> Option<&str> {
    if call.kind() != Kind::CallExpression {
        return None;
    }
    first(call)
        .filter(|target| target.kind() == Kind::ReferenceExpression)
        .and_then(name_of)
}

/// The receiver and the selector of `a.b` or `a?.b`.
pub(super) fn qualified(node: Psi<'_>) -> Option<(Psi<'_>, Psi<'_>)> {
    let is_qualified = matches!(
        node.kind(),
        Kind::DotQualifiedExpression | Kind::SafeAccessExpression
    );
    is_qualified.then(|| first(node).zip(last(node))).flatten()
}

/// How many values are passed in the parentheses of a call.
pub(super) fn arguments(call: Psi<'_>) -> usize {
    call.child(Kind::ValueArgumentList).map_or(0, |list| {
        code(list)
            .filter(|child| child.kind() == Kind::ValueArgument)
            .count()
    })
}

/// The statements of a block.
pub(super) fn statements(block: Psi<'_>) -> impl Iterator<Item = Psi<'_>> {
    code(block)
        .filter(|child| !matches!(child.kind(), Kind::LBrace | Kind::RBrace | Kind::Semicolon))
}

/// The expression after the `=` of a property or a function.
pub(super) fn initializer(declaration: Psi<'_>) -> Option<Psi<'_>> {
    code(declaration)
        .skip_while(|child| child.kind() != Kind::Assign)
        .nth(1)
}
