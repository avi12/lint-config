//! A parsed file: its text, its syntax tree and the places rules keep asking about.

use std::cell::RefCell;
use std::ops::Range;

use tree_sitter::{Node, Parser, Tree};

use crate::soft_keywords::hide_names;

thread_local! {
    static PARSER: RefCell<Option<Parser>> = const { RefCell::new(None) };
}

/// A Kotlin file, parsed once and shared by every rule.
pub struct SourceFile {
    /// The path as given.
    pub path: String,
    /// The whole text.
    pub text: String,
    tree: Tree,
    raw_strings: Vec<Range<usize>>,
    comments: Vec<Range<usize>>,
    strings: Vec<Range<usize>>,
}

impl SourceFile {
    /// Parses `text`; `None` when the parser could not run at all.
    #[must_use]
    pub fn parse(path: String, text: String) -> Option<Self> {
        let tree = PARSER.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                let mut parser = Parser::new();
                parser
                    .set_language(&tree_sitter_kotlin_ng::LANGUAGE.into())
                    .ok()?;
                *slot = Some(parser);
            }
            slot.as_mut()?.parse(hide_names(&text).as_ref(), None)
        })?;
        let mut ranges = Ranges::default();
        collect_ranges(tree.root_node(), &mut ranges);
        Some(Self {
            path,
            text,
            tree,
            raw_strings: ranges.raw_strings,
            comments: ranges.comments,
            strings: ranges.strings,
        })
    }

    /// The root of the syntax tree.
    #[must_use]
    pub fn root(&self) -> Node<'_> {
        self.tree.root_node()
    }

    /// Whether the byte `offset` lies inside a `"""` string.
    #[must_use]
    pub fn is_in_raw_string(&self, offset: usize) -> bool {
        self.raw_strings.iter().any(|range| range.contains(&offset))
    }

    /// Whether the byte `offset` lies inside a comment of any kind.
    #[must_use]
    pub fn is_in_comment(&self, offset: usize) -> bool {
        self.comments.iter().any(|range| range.contains(&offset))
    }

    /// The string literal that starts exactly at the byte `offset`, if one does.
    #[must_use]
    pub fn string_starting_at(&self, offset: usize) -> Option<&Range<usize>> {
        self.strings.iter().find(|range| range.start == offset)
    }

    /// The text of `node`; empty when the range is not valid text.
    #[must_use]
    pub fn text_of(&self, node: Node<'_>) -> &str {
        self.text.get(node.byte_range()).unwrap_or_default()
    }
}

#[derive(Default)]
struct Ranges {
    strings: Vec<Range<usize>>,
    raw_strings: Vec<Range<usize>>,
    comments: Vec<Range<usize>>,
}

fn collect_ranges(node: Node<'_>, found: &mut Ranges) {
    if node.kind().contains("comment") {
        found.comments.push(node.byte_range());
        return;
    }
    match node.kind() {
        "multiline_string_literal" => {
            found.strings.push(node.byte_range());
            found.raw_strings.push(node.byte_range());
            return;
        }
        "string_literal" => found.strings.push(node.byte_range()),
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect_ranges(child, found);
    }
}
