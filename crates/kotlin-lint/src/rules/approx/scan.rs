//! Syntax helpers the same-file rules share.

use std::ops::Range;

use tree_sitter::Node;

use crate::source::SourceFile;

/// The identifier `node` declares, from its `name` field or first identifier child.
pub(super) fn identifier_of(node: Node<'_>) -> Option<Node<'_>> {
    if let Some(named) = node.child_by_field_name("name") {
        return Some(named);
    }
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| child.kind() == "identifier")
}

/// Whether the syntax tree has a node the parser gave up on, so its declarations cannot be
/// trusted (a node the parser only inserted, such as a missing separator, is harmless).
pub(super) fn has_error(file: &SourceFile) -> bool {
    let mut is_broken = false;
    walk(file.root(), &mut |node| is_broken |= node.is_error());
    is_broken
}

/// Whether `node` carries the modifier written `word` (annotations do not count).
pub(super) fn has_modifier(file: &SourceFile, node: Node<'_>, word: &str) -> bool {
    let mut cursor = node.walk();
    let Some(modifiers) = node
        .children(&mut cursor)
        .find(|child| child.kind() == "modifiers")
    else {
        return false;
    };
    let mut inner = modifiers.walk();
    modifiers
        .children(&mut inner)
        .any(|child| child.kind() != "annotation" && file.text_of(child) == word)
}

/// Whether an annotation of `node` mentions `word` (a `@Suppress("UnusedParameter")`).
pub(super) fn is_annotated_with(file: &SourceFile, node: Node<'_>, word: &str) -> bool {
    let mut cursor = node.walk();
    let Some(modifiers) = node
        .children(&mut cursor)
        .find(|child| child.kind() == "modifiers")
    else {
        return false;
    };
    let mut inner = modifiers.walk();
    modifiers
        .children(&mut inner)
        .any(|child| child.kind() == "annotation" && file.text_of(child).contains(word))
}

/// Whether `node` is declared inside an interface.
pub(super) fn is_in_interface(node: Node<'_>) -> bool {
    let mut ancestor = node.parent();
    while let Some(parent) = ancestor {
        if parent.kind() == "class_declaration" {
            let mut cursor = parent.walk();
            let found = parent
                .children(&mut cursor)
                .any(|child| child.kind() == "interface");
            return found;
        }
        ancestor = parent.parent();
    }
    false
}

/// The first child of `node` of kind `kind`.
pub(super) fn child_of_kind<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| child.kind() == kind)
}

/// How many times `name` stands as a whole word inside `range`, comments left out.
pub(super) fn uses(file: &SourceFile, range: Range<usize>, name: &str) -> usize {
    word_offsets(file, range, name).count()
}

/// Where `name` stands as a whole word inside `range`, comments left out.
pub(super) fn word_offsets<'a>(
    file: &'a SourceFile,
    range: Range<usize>,
    name: &'a str,
) -> impl Iterator<Item = usize> + 'a {
    file.text
        .get(range.clone())
        .unwrap_or_default()
        .match_indices(name)
        .map(move |(offset, _)| range.start + offset)
        .filter(move |&start| {
            let end = start + name.len();
            is_word_edge(
                file.text
                    .get(..start)
                    .and_then(|before| before.chars().next_back()),
            ) && is_word_edge(file.text.get(end..).and_then(|after| after.chars().next()))
                && !file.is_in_comment(start)
        })
}

fn is_word_edge(neighbour: Option<char>) -> bool {
    neighbour.is_none_or(|letter| !(letter.is_alphanumeric() || letter == '_'))
}

/// Calls `visit` on `node` and on everything below it.
pub(super) fn walk<'t>(node: Node<'t>, visit: &mut impl FnMut(Node<'t>)) {
    visit(node);
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk(child, visit);
    }
}
