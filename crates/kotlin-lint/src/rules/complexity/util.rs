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
pub(super) fn lines_of_code(file: &SourceFile, node: Node<'_>) -> usize {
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
            let start = file.row_of(current.start_byte());
            let end = file.row_of(current.end_byte());
            mark(start);
            for row in start + 1..=end {
                mark(row);
            }
            return false;
        }
        if current.child_count() == 0 && current.start_byte() < current.end_byte() {
            mark(file.row_of(current.start_byte()));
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

/// The pieces of a call as detekt sees one: the grammar makes `f(x) { }` a call of a call, and
/// `a.f()` a call whose callee is a navigation.
pub(super) struct Call<'t> {
    /// What the call is made on (`a` in `a.f { }`).
    pub(super) receiver: Option<Node<'t>>,
    /// The identifier that names the called function.
    pub(super) name: Option<Node<'t>>,
    /// The call and the calls it wraps, outermost first; each holds some of the arguments.
    pub(super) layers: Vec<Node<'t>>,
}

/// `Action.run<Error> { }` and `List<Error>(size)`, which the grammar reads as `(Action.run < Error) >
/// { }` and `(List < Error) > (size)`: a comparison chain whose right side is a lambda or a
/// parenthesis is a call with explicit type arguments.
pub(super) fn is_misread_call(file: &SourceFile, node: Node<'_>) -> bool {
    let operator_of = |binary: Node<'_>| {
        binary
            .child_by_field_name("operator")
            .map(|operator| file.text_of(operator))
    };
    let (Some(left), Some(right)) = (
        node.child_by_field_name("left"),
        node.child_by_field_name("right"),
    ) else {
        return false;
    };
    node.kind() == "binary_expression"
        && operator_of(node) == Some(">")
        && matches!(right.kind(), "lambda_literal" | "parenthesized_expression")
        && left.kind() == "binary_expression"
        && operator_of(left) == Some("<")
        && left
            .child_by_field_name("left")
            .is_some_and(|callee| matches!(callee.kind(), "identifier" | "navigation_expression"))
}

impl<'t> Call<'t> {
    /// Takes `call` apart; a misread call (see [`is_misread_call`]) is taken as the call it is.
    pub(super) fn from_node(call: Node<'t>) -> Self {
        if call.kind() == "binary_expression" {
            return Self::of_misread(call);
        }
        let mut layers = vec![call];
        while let Some(callee) = layers.last().and_then(|layer| layer.child(0)) {
            if callee.kind() != "call_expression" {
                break;
            }
            layers.push(callee);
        }
        let callee = layers.last().and_then(|layer| layer.child(0));
        let (receiver, name) = match callee {
            Some(node) if node.kind() == "identifier" => (None, Some(node)),
            Some(node) if node.kind() == "navigation_expression" => {
                let mut cursor = node.walk();
                let receiver = node.child(0);
                let name = node
                    .named_children(&mut cursor)
                    .last()
                    .filter(|last| last.kind() == "identifier");
                (receiver, name)
            }
            _ => (None, None),
        };
        Self {
            receiver,
            name,
            layers,
        }
    }

    fn of_misread(binary: Node<'t>) -> Self {
        let callee = binary
            .child_by_field_name("left")
            .and_then(|left| left.child_by_field_name("left"));
        let (receiver, name) = match callee {
            Some(node) if node.kind() == "navigation_expression" => {
                let mut cursor = node.walk();
                (
                    node.child(0),
                    node.named_children(&mut cursor)
                        .last()
                        .filter(|last| last.kind() == "identifier"),
                )
            }
            Some(node) => (None, Some(node)),
            None => (None, None),
        };
        Self {
            receiver,
            name,
            layers: vec![binary],
        }
    }

    /// Whether a lambda follows the parentheses (or stands in for them).
    pub(super) fn has_trailing_lambda(&self) -> bool {
        self.layers.iter().any(|layer| {
            let mut cursor = layer.walk();
            layer
                .children(&mut cursor)
                .any(|child| matches!(child.kind(), "annotated_lambda" | "lambda_literal"))
        })
    }

    /// How many arguments the call gives, a trailing lambda included.
    pub(super) fn argument_count(&self) -> usize {
        let mut count = 0;
        for layer in &self.layers {
            let mut cursor = layer.walk();
            for child in layer.children(&mut cursor) {
                match child.kind() {
                    "value_arguments" => {
                        let mut inner = child.walk();
                        count += child
                            .named_children(&mut inner)
                            .filter(|argument| argument.kind() == "value_argument")
                            .count();
                    }
                    "annotated_lambda" | "lambda_literal" => count += 1,
                    _ => {}
                }
            }
        }
        count
    }

    /// The text of the called name.
    pub(super) fn name_in<'f>(&self, file: &'f SourceFile) -> Option<&'f str> {
        self.name.map(|name| file.text_of(name))
    }

    /// Every child after the callee, innermost layer first.
    pub(super) fn arguments(&self) -> Vec<Node<'t>> {
        let mut found = Vec::new();
        for layer in self.layers.iter().rev() {
            let mut cursor = layer.walk();
            found.extend(layer.children(&mut cursor).skip(1));
        }
        found
    }
}
