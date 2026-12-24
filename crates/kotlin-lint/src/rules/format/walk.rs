//! Tree walking shared by the format rules.

use tree_sitter::Node;

/// Calls `visit` on `node` and every node below it, parents first.
pub(super) fn each_node<'t>(node: Node<'t>, visit: &mut impl FnMut(Node<'t>)) {
    visit(node);
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        each_node(child, visit);
    }
}
