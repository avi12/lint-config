//! Tree helpers the complexity rules share: walking, lines of code and the function around a node.

use tree_sitter::Node;

use crate::source::SourceFile;

/// Visits `root` and everything under it in document order; `visit` returns whether to go into
/// the node's children.
pub(super) fn walk<'t>(root: Node<'t>, mut visit: impl FnMut(Node<'t>) -> bool) {
    let mut cursor = root.walk();
    loop {
        let is_descending = visit(cursor.node());
        if is_descending && cursor.goto_first_child() {
            continue;
        }
        loop {
            if cursor.node() == root {
                return;
            }
            if cursor.goto_next_sibling() {
                break;
            }
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}

/// Every node of `kind` under (and including) `root`, in document order.
pub(super) fn all_of_kind<'t>(root: Node<'t>, kind: &str) -> Vec<Node<'t>> {
    let mut found = Vec::new();
    walk(root, |node| {
        if node.kind() == kind {
            found.push(node);
        }
        true
    });
    found
}

/// Whether `node` is a comment of any kind.
pub(super) fn is_comment(node: Node<'_>) -> bool {
    matches!(node.kind(), "line_comment" | "block_comment")
}

/// The lines of `node` that hold code: no blank lines, no comment-only lines, and every line of a
/// string literal (detekt's `linesOfCode`).
pub(super) fn lines_of_code(node: Node<'_>) -> usize {
    let mut count = 0;
    let mut last_row = None;
    let mut mark = |row: usize| {
        if last_row.is_none_or(|last| row > last) {
            count += 1;
            last_row = Some(row);
        }
    };
    walk(node, |current| {
        if is_comment(current) {
            return false;
        }
        if matches!(
            current.kind(),
            "string_literal" | "multiline_string_literal"
        ) {
            let start = current.start_position().row;
            let end = current.end_position().row;
            mark(start);
            for row in start + 1..=end {
                mark(row);
            }
            return false;
        }
        if current.child_count() == 0 && current.start_byte() < current.end_byte() {
            mark(current.start_position().row);
        }
        true
    });
    count
}

/// The function body's code: its block, or the expression after `=`; `None` for an abstract one.
pub(super) fn function_body(function: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = function.walk();
    let body = function
        .children(&mut cursor)
        .find(|child| child.kind() == "function_body")?;
    let mut inner = body.walk();
    body.named_children(&mut inner)
        .find(|child| !is_comment(*child))
}

/// The identifier that names a declaration.
pub(super) fn name_node(declaration: Node<'_>) -> Option<Node<'_>> {
    declaration.child_by_field_name("name")
}

/// The nearest function declaration that contains `node`, if any.
pub(super) fn enclosing_function(node: Node<'_>) -> Option<Node<'_>> {
    let mut current = node.parent();
    while let Some(parent) = current {
        if parent.kind() == "function_declaration" {
            return Some(parent);
        }
        current = parent.parent();
    }
    None
}

/// The first direct child of `node` of `kind`.
pub(super) fn child_of_kind<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| child.kind() == kind)
}

/// Whether the declaration's `modifiers` hold the keyword `word` (annotations are not looked into).
pub(super) fn has_modifier(declaration: Node<'_>, word: &str) -> bool {
    let Some(modifiers) = child_of_kind(declaration, "modifiers") else {
        return false;
    };
    let mut is_found = false;
    walk(modifiers, |node| {
        if node.kind() == "annotation" {
            return false;
        }
        is_found |= node.kind() == word;
        !is_found
    });
    is_found
}

/// The class, object or interface whose body holds `node`, if any.
pub(super) fn containing_class(node: Node<'_>) -> Option<Node<'_>> {
    let mut current = node.parent();
    while let Some(parent) = current {
        match parent.kind() {
            "class_declaration" | "object_declaration" => return Some(parent),
            "function_declaration" | "secondary_constructor" | "anonymous_initializer" => {
                return None;
            }
            _ => current = parent.parent(),
        }
    }
    None
}

/// The kinds that declare a class, an object or an enum entry.
pub(super) const CLASS_LIKE: [&str; 5] = [
    "class_declaration",
    "object_declaration",
    "companion_object",
    "object_literal",
    "enum_entry",
];

/// The body of a class-like declaration, if it has one.
pub(super) fn class_body(declaration: Node<'_>) -> Option<Node<'_>> {
    child_of_kind(declaration, "class_body")
        .or_else(|| child_of_kind(declaration, "enum_class_body"))
}

/// The nearest class-like declaration that contains `node`, if any.
pub(super) fn enclosing_class_like(node: Node<'_>) -> Option<Node<'_>> {
    let mut current = node.parent();
    while let Some(parent) = current {
        if CLASS_LIKE.contains(&parent.kind()) {
            return Some(parent);
        }
        current = parent.parent();
    }
    None
}

/// The byte where a declaration starts, counting a doc comment right before it (as detekt's tree does).
pub(super) fn start_with_doc(file: &SourceFile, declaration: Node<'_>) -> usize {
    let Some(previous) = declaration.prev_sibling() else {
        return declaration.start_byte();
    };
    let is_doc = previous.kind() == "block_comment" && file.text_of(previous).starts_with("/**");
    if is_doc {
        previous.start_byte()
    } else {
        declaration.start_byte()
    }
}

/// The short names of the annotations on a declaration (`@kotlin.Deprecated(..)` gives `Deprecated`).
pub(super) fn annotation_names<'f>(file: &'f SourceFile, declaration: Node<'_>) -> Vec<&'f str> {
    let Some(modifiers) = child_of_kind(declaration, "modifiers") else {
        return Vec::new();
    };
    let mut cursor = modifiers.walk();
    modifiers
        .children(&mut cursor)
        .filter(|child| child.kind() == "annotation")
        .map(|annotation| {
            let text = file.text_of(annotation).trim_start_matches('@');
            let text = text.split_once(':').map_or(text, |(_, rest)| rest);
            let name = text
                .split(['(', ' ', '\n', '\t'])
                .next()
                .unwrap_or_default();
            name.rsplit('.').next().unwrap_or(name)
        })
        .collect()
}

/// An identifier as detekt prints it: without the backticks around a quoted name.
pub(super) fn plain(text: &str) -> &str {
    text.trim_matches('`')
}

/// Whether a function is declared inside another function or a lambda rather than in a type or file.
pub(super) fn is_local(function: Node<'_>) -> bool {
    !matches!(
        function.parent().map(|parent| parent.kind()),
        Some("class_body" | "enum_class_body" | "source_file")
    )
}

/// The kinds detekt's tree calls a binary expression (`is` and `as` are not).
const BINARY: [&str; 4] = [
    "binary_expression",
    "in_expression",
    "infix_expression",
    "range_expression",
];

/// Whether `node` is a binary expression in detekt's tree.
pub(super) fn is_binary(node: Node<'_>) -> bool {
    BINARY.contains(&node.kind())
}

/// Whether `node` is `&&` or `||`.
pub(super) fn is_logical(file: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "binary_expression"
        && node
            .child_by_field_name("operator")
            .is_some_and(|operator| matches!(file.text_of(operator), "&&" | "||"))
}
