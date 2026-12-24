//! `kdoc`: a `KDoc` stands at the start of a declaration it can document.

use tree_sitter::Node;

use super::family::{Family, Kind, is_comment, is_file, is_kdoc};
use crate::rules::Report;
use crate::rules::format::walk::each_family;
use crate::source::SourceFile;

/// Checks every `KDoc` of `file`.
pub(super) fn placement(file: &SourceFile, report: &mut Report<'_>) {
    each_family(file.root(), &mut |parent, children| {
        // the parser finds comments in strings such as "src/**/*.kt", and what it gave up on has no declarations
        if parent.is_error() || parent.kind().ends_with("string_literal") {
            return;
        }
        let mut docs = children.iter().filter(|child| is_kdoc(file, **child));
        let Some(first) = docs.next() else {
            return;
        };
        let family = Family {
            file,
            parent,
            children,
        };
        let taken = taken_docs(&family);
        for doc in std::iter::once(first).chain(docs) {
            let is_free = taken.binary_search(&doc.start_byte()).is_err();
            if is_free && !is_before_error(*doc) {
                report.report_at(doc.start_byte(), complaint(&family));
            }
        }
    });
}

/// Whether the parser lost its way right after the comment, so that what it documents is unknown.
fn is_before_error(doc: Node<'_>) -> bool {
    let mut next = doc.next_sibling();
    while let Some(node) = next.filter(|node| is_comment(*node)) {
        next = node.next_sibling();
    }
    next.is_some_and(|node| node.is_error())
}

/// Where the declarations among the children start, in order: a `KDoc` that starts there documents one.
fn taken_docs(family: &Family<'_, '_>) -> Vec<usize> {
    let mut starts = Vec::new();
    for (index, child) in family.children.iter().enumerate() {
        let is_parameter = matches!(child.kind(), "parameter" | "class_parameter");
        // a parameter takes the comments above it like a class does
        let kind = if is_parameter {
            Some(Kind::Class)
        } else {
            Kind::from_node(*child).filter(|kind| kind.takes_doc())
        };
        if let Some(kind) = kind {
            starts.push(family.bound_start(first_part(family, index), kind));
        }
    }
    starts
}

/// The index of what the declaration at `index` starts with: the parser puts the modifiers of a parameter before it.
fn first_part(family: &Family<'_, '_>, index: usize) -> usize {
    index
        .checked_sub(1)
        .filter(|before| {
            family
                .children
                .get(*before)
                .is_some_and(|node| node.kind() == "parameter_modifiers")
        })
        .unwrap_or_else(|| family.head(index))
}

fn complaint(family: &Family<'_, '_>) -> String {
    let parent = family.parent.kind();
    if is_file(family.parent) {
        return "A dangling toplevel KDoc is not allowed".to_owned();
    }
    let place = if Kind::from_node(family.parent).is_some_and(Kind::takes_doc) {
        "allowed only at start of"
    } else {
        "not allowed inside"
    };
    format!("A KDoc is {place} '{parent}'")
}
