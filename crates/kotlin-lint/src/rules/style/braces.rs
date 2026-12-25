//! `BracesOnIfStatements`, `BracesOnWhenStatements` and `MandatoryBracesLoops`.

use tree_sitter::Node;

use super::shared::{code_children, each_node};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Whether a `{ ... }` body is a block.
fn is_block(node: Node<'_>) -> bool {
    node.kind() == "block"
}

/// The `if` branches: `(then, else keyword, else)`.
fn if_parts(node: Node<'_>) -> (Option<Node<'_>>, Option<Node<'_>>, Option<Node<'_>>) {
    let children = code_children(node);
    let after_paren = children.iter().position(|child| child.kind() == ")");
    let then = after_paren
        .and_then(|index| children.get(index + 1))
        .copied();
    let else_at = children.iter().position(|child| child.kind() == "else");
    let else_keyword = else_at.and_then(|index| children.get(index)).copied();
    let else_body = else_at.and_then(|index| children.get(index + 1)).copied();
    (then, else_keyword, else_body)
}

/// Whether a navigation is a callable reference (`a::b`) rather than a qualified access.
fn is_reference(node: Node<'_>) -> bool {
    node.kind() == "navigation_expression"
        && code_children(node).iter().any(|child| child.kind() == "::")
}

/// An `else` branch detekt does not ask braces for: a binary or qualified expression.
fn is_unflagged_else(body: Node<'_>) -> bool {
    let is_qualified_call = body.kind() == "call_expression"
        && body.child(0).is_some_and(|callee| {
            callee.kind() == "navigation_expression" && !is_reference(callee)
        });
    is_qualified_call
        || (body.kind() == "navigation_expression" && !is_reference(body))
        || matches!(
            body.kind(),
            "binary_expression" | "in_expression" | "infix_expression" | "range_expression"
        )
}

pub(super) struct BracesOnIfStatements {
    pub(super) is_always: bool,
}

impl Rule for BracesOnIfStatements {
    fn id(&self) -> &'static str {
        "BracesOnIfStatements"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if !self.is_always {
            return;
        }
        each_node(file.root(), &mut |node| {
            if node.kind() != "if_expression" {
                return;
            }
            let (then, else_keyword, else_body) = if_parts(node);
            let is_then_bare = then.is_some_and(|body| !is_block(body));
            if is_then_bare {
                report.report_at(node.start_byte(), MISSING);
            }
            let is_else_bare = else_body.is_some_and(|body| {
                !is_block(body) && body.kind() != "if_expression" && !is_unflagged_else(body)
            });
            if let (true, Some(keyword)) = (is_else_bare, else_keyword) {
                report.report_at(keyword.start_byte(), MISSING);
            }
        });
    }
}

const MISSING: &str = "Missing braces on this branch, add them.";

/// What detekt's `BracesOnWhenStatements` settings can ask of a `when`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WhenPolicy {
    Necessary,
    Consistent,
    Unsupported,
}

impl WhenPolicy {
    pub(super) fn parse(value: &str) -> Self {
        match value {
            "necessary" => Self::Necessary,
            "consistent" => Self::Consistent,
            _ => Self::Unsupported,
        }
    }
}

pub(super) struct BracesOnWhenStatements {
    pub(super) single_line: WhenPolicy,
    pub(super) multi_line: WhenPolicy,
}

/// The body of a `when` entry: the node after `->`.
fn entry_body(entry: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    let children = code_children(entry);
    let arrow_at = children.iter().position(|child| child.kind() == "->")?;
    let arrow = children.get(arrow_at).copied()?;
    let body = children.get(arrow_at + 1).copied()?;
    Some((arrow, body))
}

/// Whether a braced body is one statement on one line, which the braces only wrap.
fn is_needless_block(file: &SourceFile, body: Node<'_>) -> bool {
    let statements = code_children(body)
        .iter()
        .filter(|child| child.is_named())
        .count();
    statements == 1 && !file.is_multiline(body)
}

impl Rule for BracesOnWhenStatements {
    fn id(&self) -> &'static str {
        "BracesOnWhenStatements"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            if node.kind() != "when_expression" {
                return;
            }
            let is_single = !file.is_multiline(node);
            let policy = if is_single {
                self.single_line
            } else {
                self.multi_line
            };
            let mut cursor = node.walk();
            let entries: Vec<_> = node
                .children(&mut cursor)
                .filter(|child| child.kind() == "when_entry")
                .filter_map(entry_body)
                .collect();
            let braced: Vec<_> = entries.iter().filter(|(_, body)| is_block(*body)).collect();
            match policy {
                WhenPolicy::Unsupported => {}
                WhenPolicy::Necessary => {
                    for (arrow, body) in braced {
                        if is_needless_block(file, *body) {
                            report.report_at(arrow.start_byte(), EXTRA);
                        }
                    }
                }
                WhenPolicy::Consistent => {
                    let is_needed = braced.iter().any(|(_, body)| file.is_multiline(*body));
                    if !is_needed {
                        for (arrow, body) in braced {
                            if is_needless_block(file, *body) {
                                report.report_at(arrow.start_byte(), EXTRA);
                            }
                        }
                    } else if braced.len() < entries.len() {
                        report.report_at(node.start_byte(), INCONSISTENT);
                    }
                }
            }
        });
    }
}

const EXTRA: &str = "Extra braces exist on this branch, remove them.";
const INCONSISTENT: &str =
    "Inconsistent braces, make sure all branches either have or don't have braces.";

pub(super) struct MandatoryBracesLoops;

impl Rule for MandatoryBracesLoops {
    fn id(&self) -> &'static str {
        "MandatoryBracesLoops"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn is_detekt_default_active(&self) -> bool {
        false
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let is_loop = matches!(
                node.kind(),
                "for_statement" | "while_statement" | "do_while_statement"
            );
            let Some(body) = is_loop.then(|| loop_body(node)).flatten() else {
                return;
            };
            let is_multiline_loop = file.row_of(node.start_byte()) != file.row_of(body.end_byte());
            if is_multiline_loop && !is_block(body) {
                report.report_at(
                    body.start_byte(),
                    "A multi-line loop was found that does not have braces. These should be added to improve readability.",
                );
            }
        });
    }
}

/// The statement a loop repeats. The grammar leaves a body that starts on the next line out of a
/// `for` or `while` node, so it is the statement that follows.
fn loop_body(node: Node<'_>) -> Option<Node<'_>> {
    let children = code_children(node);
    if node.kind() == "do_while_statement" {
        let after_do = children.iter().position(|child| child.kind() == "do")?;
        return children
            .get(after_do + 1)
            .copied()
            .filter(|body| body.kind() != "while");
    }
    let after_paren = children.iter().position(|child| child.kind() == ")")?;
    if let Some(body) = children.get(after_paren + 1) {
        return Some(*body);
    }
    let mut next = node.next_sibling();
    while let Some(sibling) = next {
        if !sibling.kind().contains("comment") {
            return sibling.is_named().then_some(sibling);
        }
        next = sibling.next_sibling();
    }
    None
}
