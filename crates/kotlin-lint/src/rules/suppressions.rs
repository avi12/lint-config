//! Finds the `@Suppress` annotations of a file and the code each stands on.

use crate::source::SourceFile;
use crate::suppression::Suppression;

use crate::rules::psi::{Kind, Psi, tree_of};

/// The annotations ktlint reads suppressions from.
const ANNOTATIONS: [&str; 2] = ["Suppress", "SuppressWarnings"];
/// A text every such annotation holds, so other files need no search.
const HINT: &str = "Suppress";

/// Every suppression of a ktlint rule in `file`.
pub(crate) fn suppressions_of(file: &SourceFile) -> Vec<Suppression> {
    if !file.text.contains(HINT) {
        return Vec::new();
    }
    tree_of(file).map_or_else(Vec::new, |tree| {
        tree.all(Kind::AnnotationEntry)
            .filter(|node| is_suppress(*node))
            .filter_map(suppression_of)
            .collect()
    })
}

fn is_suppress(entry: Psi<'_>) -> bool {
    entry
        .child(Kind::ConstructorCallee)
        .and_then(|callee| callee.child(Kind::TypeReference))
        .is_some_and(|name| ANNOTATIONS.contains(&name.text()))
}

fn suppression_of(entry: Psi<'_>) -> Option<Suppression> {
    let owner = entry
        .ancestors()
        .find(|node| can_be_annotated(node.kind()))?;
    let names = entry
        .leaves_from()
        .take_while(|leaf| leaf.start() < entry.end())
        .flat_map(|leaf| leaf.ancestors().take_while(move |above| *above != entry))
        .filter(|node| node.kind() == Kind::ValueArgument)
        .map(|argument| unquoted(argument.text()));
    Suppression::new(owner.start()..owner.end(), names)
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
