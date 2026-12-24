//! `IteratorNotThrowingNoSuchElementException` and `IteratorHasNextCallsNextMethod`.

use tree_sitter::Node;

use super::shared::{child_of_kind, code_children, each_node, name_node};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The `fun name` of a class body, by its name.
fn method<'tree>(file: &SourceFile, class: Node<'tree>, name: &str) -> Option<Node<'tree>> {
    let body = child_of_kind(class, "class_body")?;
    code_children(body).into_iter().find(|member| {
        member.kind() == "function_declaration"
            && name_node(*member).is_some_and(|found| file.text_of(found) == name)
    })
}

/// Whether the class names `Iterator` among its supertypes (not `MutableIterator` and the like).
fn is_iterator(file: &SourceFile, class: Node<'_>) -> bool {
    let Some(specifiers) = child_of_kind(class, "delegation_specifiers") else {
        return false;
    };
    code_children(specifiers).iter().any(|specifier| {
        let text = file.text_of(*specifier).trim();
        text == "Iterator" || text.starts_with("Iterator<")
    })
}

/// Whether the source of `node` contains something of kind `kind` whose text satisfies `matches`.
fn contains(file: &SourceFile, node: Node<'_>, kind: &str, matches: impl Fn(&str) -> bool) -> bool {
    let mut found = false;
    each_node(node, &mut |inner| {
        if inner.kind() == kind && matches(file.text_of(inner)) {
            found = true;
        }
    });
    found
}

/// A rule over each class that is an `Iterator`.
struct IteratorRule {
    id: &'static str,
    method: &'static str,
    is_reported: fn(&SourceFile, Node<'_>) -> bool,
    message: &'static str,
}

fn lacks_no_such_element(file: &SourceFile, next: Node<'_>) -> bool {
    !contains(file, next, "throw_expression", |text| {
        text.contains("NoSuchElementException")
    })
}

fn calls_next(file: &SourceFile, has_next: Node<'_>) -> bool {
    contains(file, has_next, "call_expression", |text| {
        text.trim_start_matches("this.").starts_with("next(")
    })
}

impl Rule for IteratorRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let is_type = matches!(node.kind(), "class_declaration" | "object_declaration");
            if !is_type || !is_iterator(file, node) {
                return;
            }
            let Some(target) = method(file, node, self.method) else {
                return;
            };
            if let (true, Some(name)) = ((self.is_reported)(file, target), name_node(node)) {
                report.report_at(name.start_byte(), self.message);
            }
        });
    }
}

/// The rules of this module.
pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(IteratorRule {
            id: "IteratorNotThrowingNoSuchElementException",
            method: "next",
            is_reported: lacks_no_such_element,
            message: "This implementation of Iterator does not correctly implement the next() method as it doesn't throw a NoSuchElementException when no elements remain in the Iterator.",
        }),
        Box::new(IteratorRule {
            id: "IteratorHasNextCallsNextMethod",
            method: "hasNext",
            is_reported: calls_next,
            message: "The hasNext() method of an Iterator implementation should not call the next() method.",
        }),
    ]
}
