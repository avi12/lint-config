//! Questions about the compiler-shaped tree that several of these rules ask.

use crate::rules::psi::{Kind, Psi, Tree};

/// The text of a name without its backticks.
pub(super) fn unquoted(text: &str) -> &str {
    text.trim_matches('`')
}

/// The name a declaration gives, without backticks.
pub(super) fn name_of(declaration: Psi<'_>) -> Option<&str> {
    declaration
        .child(Kind::Identifier)
        .map(|identifier| unquoted(identifier.text()))
}

/// The name a call calls, when it calls a plain name.
pub(super) fn callee(call: Psi<'_>) -> Option<&str> {
    call.first_child()
        .filter(|first| first.kind() == Kind::ReferenceExpression)
        .map(|reference| unquoted(reference.text()))
}

/// The receiver and the selector of `a.b` or `a?.b`.
pub(super) fn qualified_parts(node: Psi<'_>) -> Option<(Psi<'_>, Psi<'_>)> {
    let is_qualified = matches!(
        node.kind(),
        Kind::DotQualifiedExpression | Kind::SafeAccessExpression
    );
    let receiver = node.first_child().filter(|_| is_qualified)?;
    let selector = node.children().filter(|child| child.is_code()).last()?;
    Some((receiver, selector))
}

/// The qualified expression `node` is the selector of, as its receiver.
pub(super) fn receiver_of(node: Psi<'_>) -> Option<Psi<'_>> {
    node.parent()
        .and_then(qualified_parts)
        .filter(|(_, selector)| *selector == node)
        .map(|(receiver, _)| receiver)
}

/// `node` without the parentheses around it.
pub(super) fn unwrapped(node: Psi<'_>) -> Psi<'_> {
    let mut current = node;
    while current.kind() == Kind::Parenthesized {
        let inner = current
            .children()
            .find(|child| child.is_code() && !matches!(child.kind(), Kind::LPar | Kind::RPar));
        let Some(inner) = inner else { break };
        current = inner;
    }
    current
}

/// The kinds that declare a name others can be resolved to.
const DECLARATIONS: [Kind; 7] = [
    Kind::Class,
    Kind::ObjectDeclaration,
    Kind::TypeAlias,
    Kind::Fun,
    Kind::Property,
    Kind::ValueParameter,
    Kind::DestructuringDeclarationEntry,
];

/// Whether the file declares anything called `name`.
pub(super) fn is_declared(tree: &Tree, name: &str) -> bool {
    tree.nodes()
        .any(|node| DECLARATIONS.contains(&node.kind()) && name_of(node) == Some(name))
}

/// Whether the file declares a function called `name`.
pub(super) fn declares_function(tree: &Tree, name: &str) -> bool {
    tree.all(Kind::Fun)
        .any(|function| name_of(function) == Some(name))
}

/// What one `import` brings in.
pub(super) struct Import<'t> {
    /// The dotted path, without the `.*`.
    pub(super) path: &'t str,
    pub(super) is_wildcard: bool,
    pub(super) alias: Option<&'t str>,
}

impl<'t> Import<'t> {
    /// The name the import gives in this file; none for a wildcard.
    pub(super) fn name(&self) -> Option<&'t str> {
        if self.is_wildcard {
            return None;
        }
        self.alias
            .or_else(|| self.path.rsplit('.').next().map(unquoted))
    }
}

/// The imports of the file.
pub(super) fn imports(tree: &Tree) -> impl Iterator<Item = Import<'_>> {
    tree.all(Kind::ImportDirective).filter_map(|directive| {
        let path = directive.children().find(|child| {
            matches!(
                child.kind(),
                Kind::DotQualifiedExpression | Kind::ReferenceExpression
            )
        })?;
        Some(Import {
            path: path.text(),
            is_wildcard: directive.child(Kind::Mul).is_some(),
            alias: directive.child(Kind::ImportAlias).and_then(name_of),
        })
    })
}

/// Whether the modifiers of a declaration include `word`.
pub(super) fn has_modifier(declaration: Psi<'_>, word: &str) -> bool {
    declaration
        .child(Kind::ModifierList)
        .is_some_and(|list| list.children().any(|modifier| modifier.text() == word))
}
