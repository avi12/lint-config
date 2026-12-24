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
