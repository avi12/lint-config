//! A parsed file: its text, its syntax tree and the places rules keep asking about.

use std::cell::{OnceCell, RefCell};
use std::ops::Range;

use tree_sitter::{Node, Parser, Tree};

use crate::grammar::readable;
use crate::rules::{Suppressions, suppressions_of};

/// What some editors write before the text; no part of the code.
const BYTE_ORDER_MARK: char = '\u{feff}';

thread_local! {
    static PARSER: RefCell<Option<Parser>> = const { RefCell::new(None) };
}

/// A Kotlin file, parsed once and shared by every rule.
pub struct SourceFile {
    /// The path as given.
    pub path: String,
    /// The whole text, without a byte order mark.
    pub text: String,
    tree: Tree,
    raw_strings: Vec<Range<usize>>,
    comments: Vec<Range<usize>>,
    strings: Vec<Range<usize>>,
    /// Where each line starts.
    line_starts: Vec<usize>,
    /// Found when a ktlint rule first reports: most files have no finding at all.
    suppressions: OnceCell<Suppressions>,
}

impl SourceFile {
    /// Parses `text`; `None` when the parser could not run at all.
    #[must_use]
    pub fn parse(path: String, mut text: String) -> Option<Self> {
        if text.starts_with(BYTE_ORDER_MARK) {
            text.remove(0);
        }
        let tree = PARSER.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                let mut parser = Parser::new();
                parser
                    .set_language(&tree_sitter_kotlin_ng::LANGUAGE.into())
                    .ok()?;
                *slot = Some(parser);
            }
            slot.as_mut()?.parse(readable(&text).as_ref(), None)
        })?;
        let mut ranges = Ranges::default();
        collect_ranges(tree.root_node(), &mut ranges);
        let line_starts = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(index, _)| index + 1))
            .collect();
        Some(Self {
            path,
            text,
            tree,
            raw_strings: ranges.raw_strings,
            comments: ranges.comments,
            strings: ranges.strings,
            line_starts,
            suppressions: OnceCell::new(),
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

    /// The zero-based line of the byte `offset`; the rows of the tree itself may differ (see [`crate::grammar`]).
    #[must_use]
    pub fn row_of(&self, offset: usize) -> usize {
        self.line_starts
            .partition_point(|start| *start <= offset)
            .saturating_sub(1)
    }

    /// Whether `node` starts and ends on different lines.
    #[must_use]
    pub fn is_multiline(&self, node: Node<'_>) -> bool {
        self.row_of(node.start_byte()) != self.row_of(node.end_byte())
    }

    /// The one-based line and column of the byte `offset`; the column counts UTF-16 units, as the JVM does.
    #[must_use]
    pub fn position_of(&self, offset: usize) -> (usize, usize) {
        let line = self.line_starts.partition_point(|start| *start <= offset);
        let line_start = line
            .checked_sub(1)
            .and_then(|index| self.line_starts.get(index))
            .copied()
            .unwrap_or_default();
        let before = self.text.get(line_start..offset).unwrap_or_default();
        (line, before.encode_utf16().count() + 1)
    }

    /// Whether a `@Suppress` around the byte `offset` hides the ktlint rule `id` there.
    pub(crate) fn is_suppressed(&self, id: &str, offset: usize) -> bool {
        self.suppressions
            .get_or_init(|| suppressions_of(self))
            .ktlint
            .iter()
            .any(|suppression| suppression.hides(id, offset))
    }

    /// Whether a `@Suppress` around the byte `offset` hides the detekt rule `id` of the rule set `set` there.
    pub(crate) fn is_detekt_suppressed(&self, id: &str, set: Option<&str>, offset: usize) -> bool {
        self.suppressions
            .get_or_init(|| suppressions_of(self))
            .detekt
            .iter()
            .any(|suppression| suppression.hides(id, set, offset))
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
