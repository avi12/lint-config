//! Helpers the style rules share: walking the tree, reading modifiers and recognising test paths.

use tree_sitter::Node;

use crate::source::SourceFile;

/// Calls `visit` on `root` and every node under it, parents before children.
pub(super) fn each_node<'tree>(root: Node<'tree>, visit: &mut impl FnMut(Node<'tree>)) {
    let mut cursor = root.walk();
    let mut is_descending = true;
    loop {
        if is_descending {
            visit(cursor.node());
            if cursor.goto_first_child() {
                continue;
            }
        }
        if cursor.goto_next_sibling() {
            is_descending = true;
        } else if cursor.goto_parent() && cursor.node().id() != root.id() {
            is_descending = false;
        } else {
            return;
        }
    }
}

/// The children of `node` that are not comments.
pub(super) fn code_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .filter(|child| !child.kind().contains("comment"))
        .collect()
}

/// Whether the node starts and ends on different lines.
pub(super) fn is_multiline(node: Node<'_>) -> bool {
    node.start_position().row != node.end_position().row
}

/// The path folders detekt's default config leaves out of many rules (test source sets).
const TEST_FOLDERS: [&str; 8] = [
    "test",
    "androidTest",
    "commonTest",
    "jvmTest",
    "androidUnitTest",
    "androidInstrumentedTest",
    "jsTest",
    "iosTest",
];

/// Whether `path` is inside a test source set, as the default `excludes` of many detekt rules say.
pub(super) fn is_test_path(path: &str) -> bool {
    path.split(['/', '\\'])
        .any(|part| TEST_FOLDERS.contains(&part))
}

/// The closest ancestor of `node` whose kind is one of `kinds`.
pub(super) fn ancestor_of_kind<'tree>(node: Node<'tree>, kinds: &[&str]) -> Option<Node<'tree>> {
    let mut current = node.parent();
    while let Some(parent) = current {
        if kinds.contains(&parent.kind()) {
            return Some(parent);
        }
        current = parent.parent();
    }
    None
}

/// The first child of `node` of kind `kind`.
pub(super) fn child_of_kind<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| child.kind() == kind)
}

/// The words of the modifiers of a declaration (`public`, `override`, `data`, ...), in order,
/// without its annotations.
pub(super) fn modifier_words<'file>(file: &'file SourceFile, node: Node<'_>) -> Vec<&'file str> {
    let Some(modifiers) = child_of_kind(node, "modifiers") else {
        return Vec::new();
    };
    let mut cursor = modifiers.walk();
    modifiers
        .children(&mut cursor)
        .filter(|child| child.kind() != "annotation" && !child.kind().contains("comment"))
        .map(|child| file.text_of(child).trim())
        .collect()
}

/// Whether the declaration has the modifier `word`.
pub(super) fn has_modifier(file: &SourceFile, node: Node<'_>, word: &str) -> bool {
    modifier_words(file, node).contains(&word)
}

/// Whether the text of a comment node is a `KDoc` (`/** ... */`).
pub(super) fn is_kdoc(file: &SourceFile, comment: Node<'_>) -> bool {
    let text = file.text_of(comment);
    comment.kind() == "block_comment" && text.starts_with("/**") && text != "/**/"
}

/// Whether a `KDoc` belongs to the declaration: just before it (line comments may sit between) or
/// among its modifiers.
pub(super) fn has_kdoc(file: &SourceFile, node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    let has_inside = node.children(&mut cursor).any(|child| is_kdoc(file, child));
    if has_inside {
        return true;
    }
    let mut previous = node.prev_sibling();
    while let Some(sibling) = previous {
        if sibling.kind() == "line_comment" {
            previous = sibling.prev_sibling();
            continue;
        }
        return is_kdoc(file, sibling);
    }
    false
}

/// The declaration's own name (its first `identifier` child).
pub(super) fn name_node(node: Node<'_>) -> Option<Node<'_>> {
    child_of_kind(node, "identifier")
}
