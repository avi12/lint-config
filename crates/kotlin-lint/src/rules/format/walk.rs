//! Tree walking shared by the format rules and the blank-line rules.

use tree_sitter::Node;

/// Calls `visit` on `node` and every node below it, parents first.
pub(in crate::rules) fn each_node<'t>(node: Node<'t>, visit: &mut impl FnMut(Node<'t>)) {
    each_family(node, &mut |parent, _| visit(parent));
}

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

/// Whether `node` is the body of a class; the grammar reads the one after `: Base by value {` as a lambda.
pub(in crate::rules) fn is_class_body(node: Node<'_>) -> bool {
    match node.kind() {
        "class_body" | "enum_class_body" => true,
        "ERROR" => {
            let mut cursor = node.walk();
            node.children(&mut cursor)
                .any(|child| child.kind() == "enum_entry")
        }
        "lambda_literal" => is_misread_body(node),
        _ => false,
    }
}

fn is_misread_body(lambda: Node<'_>) -> bool {
    let end = lambda.end_byte();
    let mut current = lambda.parent();
    while let Some(node) = current.filter(|node| node.end_byte() == end) {
        if node.kind() == "explicit_delegation" {
            return true;
        }
        current = node.parent();
    }
    false
}
