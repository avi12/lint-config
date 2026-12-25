//! What a declaration of the tree says about itself.

use super::{Kind, Psi, Tree};

/// The words that set who can see a declaration, `public` aside.
const NARROWING: [&str; 3] = ["private", "protected", "internal"];

/// What a declaration that others outside its scope can name stands in, all the way up.
const OPEN_SCOPES: [Kind; 5] = [
    Kind::File,
    Kind::Class,
    Kind::ObjectDeclaration,
    Kind::EnumEntry,
    Kind::ClassBody,
];

impl<'t> Psi<'t> {
    /// Whether the declaration has the modifier `word`.
    pub(in crate::rules) fn has_modifier(self, word: &str) -> bool {
        self.child(Kind::ModifierList).is_some_and(|list| {
            list.children()
                .any(|modifier| modifier.kind() == Kind::Modifier && modifier.text() == word)
        })
    }

    /// The annotations before the declaration.
    pub(in crate::rules) fn annotations(self) -> impl Iterator<Item = Self> + use<'t> {
        self.child(Kind::ModifierList)
            .into_iter()
            .flat_map(Self::children)
            .filter(|child| child.kind() == Kind::AnnotationEntry)
    }

    /// The word that narrows who can see the declaration; `None` for a public one.
    pub(in crate::rules) fn visibility(self) -> Option<&'static str> {
        NARROWING.into_iter().find(|word| self.has_modifier(word))
    }

    /// The leaf that names the declaration.
    pub(in crate::rules) fn name(self) -> Option<Self> {
        self.child(Kind::Identifier)
    }

    /// The classes, objects and enum entries around it, the closest first.
    pub(in crate::rules) fn owners(self) -> impl Iterator<Item = Self> + use<'t> {
        self.ancestors().filter(|node| {
            matches!(
                node.kind(),
                Kind::Class | Kind::ObjectDeclaration | Kind::EnumEntry
            )
        })
    }

    /// Whether it is local: inside a function, a value, an initializer or an anonymous object.
    pub(in crate::rules) fn is_local(self) -> bool {
        self.ancestors()
            .any(|node| !OPEN_SCOPES.contains(&node.kind()))
    }

    /// Whether a `KDoc` belongs to the declaration, before it or among its modifiers.
    pub(in crate::rules) fn has_doc(self) -> bool {
        let has_one = |node: Self| node.child(Kind::DocComment).is_some();
        has_one(self) || self.child(Kind::ModifierList).is_some_and(has_one)
    }
}

impl Tree {
    /// The property whose name starts at the byte `offset`.
    pub(in crate::rules) fn property_named_at(&self, offset: usize) -> Option<Psi<'_>> {
        self.all(Kind::Property)
            .find(|property| property.name().is_some_and(|leaf| leaf.start() == offset))
    }
}

/// The text of a name without its backticks.
pub(in crate::rules) fn unquoted(text: &str) -> &str {
    text.trim_matches('`')
}
