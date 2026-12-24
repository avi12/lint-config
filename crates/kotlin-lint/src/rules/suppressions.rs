//! Finds the `@Suppress` annotations of a file and the code each stands on.

use crate::source::SourceFile;
use crate::suppression::{DetektSuppression, Suppression};

use crate::rules::psi::{Kind, Psi, tree_of};

/// The annotations ktlint reads suppressions from.
const ANNOTATIONS: [&str; 2] = ["Suppress", "SuppressWarnings"];
/// A text every such annotation holds, so other files need no search.
const HINT: &str = "Suppress";

/// The suppressions of a file, as each tool reads them.
#[derive(Default)]
pub(crate) struct Suppressions {
    pub(crate) ktlint: Vec<Suppression>,
    pub(crate) detekt: Vec<DetektSuppression>,
}

/// Every suppression in `file`.
pub(crate) fn suppressions_of(file: &SourceFile) -> Suppressions {
    let mut found = Suppressions::default();
    if !file.text.contains(HINT) {
        return found;
    }
    let Some(tree) = tree_of(file) else {
        return found;
    };
    for entry in tree
        .all(Kind::AnnotationEntry)
        .filter(|node| is_suppress(*node))
    {
        let Some(owner) = owner_of(entry) else {
            continue;
        };
        let range = owner.start()..owner.end();
        found
            .ktlint
            .extend(Suppression::new(range.clone(), names_of(entry)));
        found
            .detekt
            .push(DetektSuppression::new(range, names_of(entry)));
    }
    found
}

fn is_suppress(entry: Psi<'_>) -> bool {
    entry
        .child(Kind::ConstructorCallee)
        .and_then(|callee| callee.child(Kind::TypeReference))
        .is_some_and(|name| ANNOTATIONS.contains(&name.text()))
}

fn owner_of(entry: Psi<'_>) -> Option<Psi<'_>> {
    entry.ancestors().find(|node| can_be_annotated(node.kind()))
}

fn names_of(entry: Psi<'_>) -> impl Iterator<Item = &str> {
    entry
        .leaves_from()
        .take_while(move |leaf| leaf.start() < entry.end())
        .flat_map(move |leaf| leaf.ancestors().take_while(move |above| *above != entry))
        .filter(|node| node.kind() == Kind::ValueArgument)
        .map(|argument| unquoted(argument.text()))
}

fn unquoted(text: &str) -> &str {
    text.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(text)
}

/// Whether Kotlin's tree calls a node of `kind` annotated: files, declarations, types and annotated expressions.
const fn can_be_annotated(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::File
            | Kind::Script
            | Kind::ScriptInitializer
            | Kind::Class
            | Kind::ClassInitializer
            | Kind::EnumEntry
            | Kind::Fun
            | Kind::FunctionLiteral
            | Kind::ObjectDeclaration
            | Kind::PrimaryConstructor
            | Kind::SecondaryConstructor
            | Kind::Property
            | Kind::PropertyAccessor
            | Kind::BackingField
            | Kind::TypeAlias
            | Kind::DestructuringDeclaration
            | Kind::DestructuringDeclarationEntry
            | Kind::ValueParameter
            | Kind::TypeParameter
            | Kind::TypeReference
            | Kind::AnnotatedExpression
    )
}
