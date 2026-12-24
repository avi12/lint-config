//! Tree walking for the import rules.

use tree_sitter::Node;

/// Calls `visit` on `root` and every node below it with the node's children, parents first.
pub(in crate::rules) fn each_family<'t>(
    root: Node<'t>,
    visit: &mut impl FnMut(Node<'t>, &[Node<'t>]),
) {
    let mut stack = Vec::new();
    descend(root, &mut stack, visit);
}

/// The children of every node on the way down lie one after the other on `stack`, so a walk allocates once.
fn descend<'t>(
    node: Node<'t>,
    stack: &mut Vec<Node<'t>>,
    visit: &mut impl FnMut(Node<'t>, &[Node<'t>]),
) {
    let base = stack.len();
    let mut cursor = node.walk();
    stack.extend(node.children(&mut cursor));
    visit(node, stack.get(base..).unwrap_or_default());
    let end = stack.len();
    for index in base..end {
        if let Some(child) = stack.get(index).copied() {
            descend(child, stack, visit);
        }
    }
    stack.truncate(base);
}
