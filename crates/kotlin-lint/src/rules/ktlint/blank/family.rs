//! The children of one node as ktlint's syntax tree has them: which are declarations, and where each one starts once
//! the comments above it are counted in.

use std::path::Path;

use tree_sitter::Node;

use crate::rules::format::layout::{newlines, run_before};
use crate::rules::format::walk::is_class_body;
use crate::source::SourceFile;

/// What a declaration is to ktlint.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// A class, an interface or an enum class.
    Class,
    Object,
    Function,
    Property,
    Initializer,
    Constructor,
    TypeAlias,
    EnumEntry,
    /// A getter or a setter, which most rules do not count as a declaration.
    Accessor,
}

impl Kind {
    /// The kind of `node`, `None` when it declares nothing.
    pub(super) fn from_node(node: Node<'_>) -> Option<Self> {
        match node.kind() {
            "class_declaration" => Some(Self::Class),
            "object_declaration" | "companion_object" => Some(Self::Object),
            "function_declaration" | "anonymous_function" => Some(Self::Function),
            "property_declaration" => (!is_destructuring(node)).then_some(Self::Property),
            "anonymous_initializer" => Some(Self::Initializer),
            "secondary_constructor" => Some(Self::Constructor),
            "type_alias" => Some(Self::TypeAlias),
            "enum_entry" => Some(Self::EnumEntry),
            "getter" | "setter" => Some(Self::Accessor),
            _ => None,
        }
    }

    /// Whether a `KDoc` may document it.
    pub(super) fn takes_doc(self) -> bool {
        !matches!(self, Self::Initializer | Self::Accessor)
    }
}

fn is_destructuring(property: Node<'_>) -> bool {
    let mut cursor = property.walk();
    property
        .children(&mut cursor)
        .any(|child| child.kind() == "multi_variable_declaration")
}

/// Whether `node` is a comment.
pub(super) fn is_comment(node: Node<'_>) -> bool {
    matches!(node.kind(), "line_comment" | "block_comment")
}

/// Whether the comment `node` is a `KDoc`.
pub(super) fn is_kdoc(file: &SourceFile, node: Node<'_>) -> bool {
    let text = file.text_of(node);
    text.starts_with("/**") && text != "/**/"
}

/// Where `node` ends, without the line break the parser may count in.
pub(super) fn end_of(file: &SourceFile, node: Node<'_>) -> usize {
    let length = file.text_of(node).trim_end_matches(['\n', '\r']).len();
    node.start_byte() + length
}

/// Where the last code of `node` ends: the parser lets some nodes run on over the comments after them.
pub(super) fn code_end(file: &SourceFile, node: Node<'_>) -> usize {
    let mut last = node;
    loop {
        let mut cursor = last.walk();
        let Some(child) = last
            .children(&mut cursor)
            .filter(|child| !is_comment(*child))
            .last()
        else {
            return end_of(file, last);
        };
        last = child;
    }
}

/// Whether `node` is annotations the parser cut off from the declaration below them: it reads `@Name(Outer.CONSTANT)`
/// above a class as an annotated expression in parentheses.
fn is_loose_annotation(node: Node<'_>) -> bool {
    let mut current = node;
    while current.kind() == "annotated_expression" {
        let mut cursor = current.walk();
        let Some(last) = current.children(&mut cursor).last() else {
            return false;
        };
        current = last;
    }
    current.kind() == "parenthesized_expression" && current.id() != node.id()
}

/// Whether `node` is the whole file, which is an error node when the parser gave up on some part of it.
pub(super) fn is_file(node: Node<'_>) -> bool {
    node.kind() == "source_file" || (node.is_error() && node.parent().is_none())
}

/// A node with its children.
pub(super) struct Family<'a, 't> {
    pub(super) file: &'t SourceFile,
    pub(super) parent: Node<'t>,
    pub(super) children: &'a [Node<'t>],
}

impl<'t> Family<'_, 't> {
    /// The text between two offsets.
    pub(super) fn gap(&self, start: usize, end: usize) -> &'t str {
        self.file.text.get(start..end).unwrap_or_default()
    }

    /// The index of the first part of the declaration at `index`: the annotations the parser cut off, or `index`.
    pub(super) fn head(&self, index: usize) -> usize {
        let before = self.children.get(..index).unwrap_or_default();
        let cut_off = before
            .iter()
            .rev()
            .take_while(|node| is_loose_annotation(**node))
            .count();
        index - cut_off
    }

    /// The code before the child at `index`: no comment, and no comma, which ktlint puts inside an enum entry. `None`
    /// too when a semicolon that is no part of a property stands between.
    pub(super) fn previous_code(&self, index: usize) -> Option<Node<'t>> {
        let before = self.children.get(..index)?;
        let position = before
            .iter()
            .rposition(|child| !is_comment(*child) && child.kind() != ",")?;
        let previous = before.get(position).copied()?;
        let takes_semicolon = matches!(
            Kind::from_node(previous),
            Some(Kind::Property | Kind::EnumEntry)
        );
        let has_semicolon = !takes_semicolon && self.has_semicolon_between(position, index);
        (!has_semicolon).then_some(previous)
    }

    /// Whether a semicolon the tree leaves out stands between two children, outside the comments there.
    fn has_semicolon_between(&self, from: usize, to: usize) -> bool {
        self.children
            .windows(2)
            .skip(from)
            .take(to - from)
            .filter_map(|pair| match pair {
                [left, right] => Some(self.gap(end_of(self.file, *left), right.start_byte())),
                _ => None,
            })
            .any(|gap| gap.contains(';'))
    }

    /// Whether statements stand here rather than members: a block or a lambda that is no class body in disguise, or
    /// the top of a script.
    pub(super) fn is_local(&self) -> bool {
        let is_script_top = is_file(self.parent)
            && Path::new(&self.file.path)
                .extension()
                .is_some_and(|extension| extension == "kts");
        let is_statements = matches!(self.parent.kind(), "block" | "lambda_literal");
        is_script_top || (is_statements && !is_class_body(self.parent))
    }

    /// Where the declaration at `index` starts for ktlint: at the nearest `KDoc` before it, else at the first of the
    /// comments right above it.
    pub(super) fn bound_start(&self, index: usize, kind: Kind) -> usize {
        let Some(node) = self.children.get(index) else {
            return 0;
        };
        let first = self.first_free_comment(index);
        let comments = self.children.get(first..index).unwrap_or_default();
        if let Some(doc) = comments.iter().rfind(|child| is_kdoc(self.file, **child)) {
            return doc.start_byte();
        }
        let takes_doc_only = kind == Kind::Property && self.is_local();
        if takes_doc_only {
            return node.start_byte();
        }
        let mut start = node.start_byte();
        let mut next = node.start_byte();
        for (position, comment) in comments.iter().enumerate().rev() {
            if newlines(self.gap(end_of(self.file, *comment), next)) > 1 {
                break;
            }
            next = comment.start_byte();
            let run = run_before(&self.file.text, next);
            let gap = self.gap(run.start, run.end);
            let is_glued_to_code = gap.is_empty() && position == 0;
            if gap.contains('\n') || is_glued_to_code || run.start == 0 {
                start = next;
            }
        }
        start
    }

    /// The first comment before `index` that the declaration before it has not taken: one takes those that end its
    /// line. An enum entry ends with its comma, and leaves the comment after that to the next one.
    fn first_free_comment(&self, index: usize) -> usize {
        let before = self.children.get(..index).unwrap_or_default();
        let code = before.iter().rposition(|child| !is_comment(*child));
        let first = code.map_or(0, |position| position + 1);
        let Some(previous) = code.and_then(|position| before.get(position)) else {
            return first;
        };
        let kind = Kind::from_node(*previous);
        // a property takes its semicolon too
        let ends: &[char] = if kind == Some(Kind::Property) {
            &['\n']
        } else {
            &['\n', ';']
        };
        let takes_comments =
            previous.kind() == "import" || kind.is_some_and(|kind| kind != Kind::EnumEntry);
        if !takes_comments {
            return first;
        }
        let mut end = end_of(self.file, *previous);
        let taken = before
            .iter()
            .skip(first)
            .take_while(|comment| {
                let gap = self.gap(end, comment.start_byte());
                end = end_of(self.file, **comment);
                !gap.contains(ends)
            })
            .count();
        first + taken
    }
}
