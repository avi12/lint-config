//! Helpers the style rules share: walking the tree, reading modifiers and recognising test paths.

use tree_sitter::Node;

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
