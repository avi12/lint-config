//! Reading the shapes of the tree the idiom rules ask about: nodes, calls, operators, names.

use tree_sitter::Node;

use crate::source::SourceFile;

/// Calls `visit` on `node` and on everything below it, parents first.
pub(super) fn walk<'t>(node: Node<'t>, visit: &mut impl FnMut(Node<'t>)) {
    visit(node);
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk(child, visit);
    }
}

/// Whether the grammar gave up somewhere under `node`. A node it only inserted, such as a missing
/// separator, is harmless.
fn is_broken(node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    node.is_error() || node.children(&mut cursor).any(is_broken)
}

/// Calls `visit` on every node of the top-level declarations the grammar read whole: the ones it
/// gave up on cannot be trusted, so they get no call at all.
pub(super) fn each_sound_node<'t>(file: &'t SourceFile, visit: &mut impl FnMut(Node<'t>)) {
    let root = file.root();
    let mut cursor = root.walk();
    for declaration in root.children(&mut cursor) {
        if !is_broken(declaration) {
            walk(declaration, visit);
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

/// The named children of `node` that are not comments.
pub(super) fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut found = code_children(node);
    found.retain(Node::is_named);
    found
}

/// The first child of `node` of kind `kind`.
pub(super) fn child_of_kind<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| child.kind() == kind)
}

/// Whether the declaration has the modifier `word`; annotations do not count.
pub(super) fn has_modifier(file: &SourceFile, node: Node<'_>, word: &str) -> bool {
    child_of_kind(node, "modifiers").is_some_and(|found| {
        code_children(found)
            .into_iter()
            .any(|child| child.kind() != "annotation" && file.text_of(child).trim() == word)
    })
}

/// Where a declaration starts for detekt: at its `KDoc` when one sits just before it.
pub(super) fn declaration_start(file: &SourceFile, node: Node<'_>) -> usize {
    node.prev_sibling()
        .filter(|previous| {
            previous.kind() == "block_comment" && file.text_of(*previous).starts_with("/**")
        })
        .map_or(node.start_byte(), |doc| doc.start_byte())
}

/// Whether `node` is the `null` literal.
pub(super) fn is_null(file: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "identifier" && file.text_of(node) == "null"
}

/// The sides and the operator of a binary expression.
pub(super) fn binary<'f, 't>(
    file: &'f SourceFile,
    node: Node<'t>,
) -> Option<(Node<'t>, &'f str, Node<'t>)> {
    if node.kind() != "binary_expression" {
        return None;
    }
    let [left, operator, right] = code_children(node)[..] else {
        return None;
    };
    Some((left, file.text_of(operator), right))
}

/// What stands beside `null` in an `==` or `!=` comparison, with the operator.
pub(super) fn null_comparison<'f, 't>(
    file: &'f SourceFile,
    node: Node<'t>,
) -> Option<(Node<'t>, &'f str)> {
    let (left, operator, right) = binary(file, node)?;
    if !matches!(operator, "==" | "!=") {
        return None;
    }
    if is_null(file, right) {
        return Some((left, operator));
    }
    is_null(file, left).then_some((right, operator))
}

/// The receiver, the access (`.` or `?.`) and the member of a navigation expression.
pub(super) fn navigation<'f, 't>(
    file: &'f SourceFile,
    node: Node<'t>,
) -> Option<(Node<'t>, &'f str, Node<'t>)> {
    if node.kind() != "navigation_expression" {
        return None;
    }
    let [receiver, access, member] = code_children(node)[..] else {
        return None;
    };
    Some((receiver, file.text_of(access), member))
}

/// A call taken apart.
pub(super) struct Call<'t> {
    /// The name called.
    pub(super) callee: Node<'t>,
    /// What it is called on, when it is qualified.
    pub(super) receiver: Option<Node<'t>>,
    /// The `value_argument` nodes between the parentheses.
    pub(super) arguments: Vec<Node<'t>>,
    /// The trailing lambda.
    pub(super) lambda: Option<Node<'t>>,
}

impl<'t> Call<'t> {
    /// Reads a `call_expression` whose callee is a plain or a qualified name.
    pub(super) fn read(file: &SourceFile, node: Node<'t>) -> Option<Self> {
        if node.kind() != "call_expression" {
            return None;
        }
        let children = named_children(node);
        let (target, rest) = children.split_first()?;
        let lambda = rest
            .iter()
            .find(|child| child.kind() == "annotated_lambda")
            .and_then(|found| lambda_in(*found));
        let arguments = rest
            .iter()
            .find(|child| child.kind() == "value_arguments")
            .map(|list| named_children(*list));
        let (callee, receiver, inner) = match target.kind() {
            "identifier" => (*target, None, None),
            "navigation_expression" => {
                let (receiver, _, callee) = navigation(file, *target)?;
                (callee, Some(receiver), None)
            }
            "call_expression" if arguments.is_none() => {
                let inner = Self::read(file, *target)?;
                (inner.callee, inner.receiver, Some(inner))
            }
            _ => return None,
        };
        let (inner_arguments, inner_lambda) =
            inner.map_or_else(Default::default, |call| (call.arguments, call.lambda));
        Some(Self {
            callee,
            receiver,
            arguments: arguments.unwrap_or(inner_arguments),
            lambda: lambda.or(inner_lambda),
        })
    }

    /// The lambda the call ends with, or passes as its only argument.
    pub(super) fn any_lambda(&self) -> Option<Node<'t>> {
        if let Some(found) = self.lambda {
            return self.arguments.is_empty().then_some(found);
        }
        let [argument] = self.arguments[..] else {
            return None;
        };
        argument_value(argument).filter(|value| value.kind() == "lambda_literal")
    }

    /// Whether nothing at all is passed.
    pub(super) fn is_bare(&self) -> bool {
        self.arguments.is_empty() && self.lambda.is_none()
    }
}

/// The lambda literal inside a trailing-lambda node, past its label and annotations.
fn lambda_in(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() == "lambda_literal" {
        return Some(node);
    }
    named_children(node).into_iter().find_map(lambda_in)
}

/// The value of an argument, past its name.
pub(super) fn argument_value(argument: Node<'_>) -> Option<Node<'_>> {
    named_children(argument).last().copied()
}

/// The statements of a lambda or a block, the lambda's parameters left out.
pub(super) fn statements(body: Node<'_>) -> Vec<Node<'_>> {
    let mut found = named_children(body);
    found.retain(|child| child.kind() != "lambda_parameters");
    found
}

/// The block or the expression of a function's body, with whether it is a block.
pub(super) fn function_body(function: Node<'_>) -> Option<(Node<'_>, bool)> {
    let body = child_of_kind(function, "function_body")?;
    let inner = named_children(body).first().copied()?;
    Some((inner, inner.kind() == "block"))
}
