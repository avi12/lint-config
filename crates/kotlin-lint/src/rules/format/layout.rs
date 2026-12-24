//! The whitespace of a file as ktlint's syntax tree cuts it: one run between two pieces of code, with what lies inside
//! comments, strings and backticked names left out.

use std::ops::Range;

use tree_sitter::Node;

use crate::source::SourceFile;

/// Whether `symbol` is whitespace to Kotlin (a `\r` counts, so that a file with Windows line ends reads the same).
pub(in crate::rules) fn is_space(symbol: char) -> bool {
    matches!(symbol, ' ' | '\t' | '\n' | '\r' | '\u{c}')
}

/// How many line breaks `text` holds.
pub(in crate::rules) fn newlines(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\n').count()
}

/// Whether `text` is nothing but whitespace.
pub(in crate::rules) fn is_blank(text: &str) -> bool {
    text.chars().all(is_space)
}

/// The byte offset `units` UTF-16 units after `from`, line ends counting as one: how ktlint counts offsets.
pub(in crate::rules) fn advance(text: &str, from: usize, units: usize) -> usize {
    let (offset, rest) = advance_within(text, from, units);
    let width = text.get(offset..).and_then(|after| after.chars().next());
    offset + width.filter(|_| rest > 0).map_or(0, char::len_utf8)
}

/// Like [`advance`], but gives the start of the character the place lies in, and the units from there to it.
pub(in crate::rules) fn advance_within(text: &str, from: usize, units: usize) -> (usize, usize) {
    if units == 0 {
        return (from, 0);
    }
    let mut left = units;
    for (index, symbol) in text.get(from..).unwrap_or_default().char_indices() {
        if left < symbol.len_utf16() {
            return (from + index, left);
        }
        if symbol == '\r' {
            continue;
        }
        left -= symbol.len_utf16();
    }
    (text.len(), 0)
}

/// The whitespace that ends at the byte `end`.
pub(in crate::rules) fn run_before(text: &str, end: usize) -> Range<usize> {
    let before = text.get(..end).unwrap_or_default();
    before.trim_end_matches(is_space).len()..end
}

/// The whitespace that starts at the byte `start`.
pub(in crate::rules) fn run_after(text: &str, start: usize) -> Range<usize> {
    let after = text.get(start..).unwrap_or_default();
    let length = after.len() - after.trim_start_matches(is_space).len();
    start..start + length
}

/// Where the second line break of the whitespace `gap` (which starts at `start`) is.
pub(in crate::rules) fn second_line_break(gap: &str, start: usize) -> Option<usize> {
    let first = gap.find('\n')?;
    let second = first + 1 + gap.get(first + 1..)?.find('\n')?;
    let has_return = gap.get(..second)?.ends_with('\r');
    Some(start + second - usize::from(has_return))
}

/// A piece of the text that is not laid out: a comment, the literal part of a string or a backticked name.
#[derive(Clone)]
pub(super) struct Opaque {
    pub(super) range: Range<usize>,
    pub(super) kind: OpaqueKind,
}

/// What an opaque piece is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum OpaqueKind {
    Comment,
    Text,
    /// The literal part of a `"""` string that spans lines.
    RawText,
    Name,
}

/// The opaque pieces of a file in source order.
pub(super) struct Layout<'f> {
    pub(super) text: &'f str,
    pub(super) opaque: Vec<Opaque>,
}

impl<'f> Layout<'f> {
    /// Reads `file`.
    pub(super) fn new(file: &'f SourceFile) -> Self {
        let mut opaque = Vec::new();
        collect(file, file.root(), &mut opaque);
        Self {
            text: &file.text,
            opaque,
        }
    }

    /// The ranges of text between the opaque pieces.
    pub(super) fn code(&self) -> impl Iterator<Item = Range<usize>> {
        let starts = std::iter::once(0).chain(self.opaque.iter().map(|piece| piece.range.end));
        let ends = self
            .opaque
            .iter()
            .map(|piece| piece.range.start)
            .chain(std::iter::once(self.text.len()));
        starts.zip(ends).map(|(start, end)| start..end)
    }

    /// Every run of whitespace, each as long as it goes.
    pub(super) fn whitespace(&self) -> impl Iterator<Item = Range<usize>> {
        self.code().flat_map(|range| {
            let text = self.text.get(range.clone()).unwrap_or_default();
            let mut position = 0;
            std::iter::from_fn(move || {
                let rest = text.get(position..)?;
                let start = position + rest.find(is_space)?;
                let run = run_after(text, start);
                position = run.end;
                Some(range.start + run.start..range.start + run.end)
            })
        })
    }

    /// The opaque piece around the byte `offset`.
    pub(super) fn piece_around(&self, offset: usize) -> Option<&Opaque> {
        let index = self
            .opaque
            .partition_point(|piece| piece.range.end <= offset);
        self.opaque
            .get(index)
            .filter(|piece| piece.range.contains(&offset))
    }

    /// Where the comment that starts at the byte `offset` ends.
    pub(super) fn comment_from(&self, offset: usize) -> Option<usize> {
        self.piece_around(offset)
            .filter(|piece| piece.kind == OpaqueKind::Comment)
            .map(|piece| piece.range.end)
    }

    /// Where the comment that ends at the byte `end` starts.
    pub(super) fn comment_until(&self, end: usize) -> Option<usize> {
        self.piece_around(end.checked_sub(1)?)
            .filter(|piece| piece.kind == OpaqueKind::Comment)
            .map(|piece| piece.range.start)
    }
}

fn collect(file: &SourceFile, node: Node<'_>, opaque: &mut Vec<Opaque>) {
    let mut push = |range: Range<usize>, kind| {
        if !range.is_empty() {
            opaque.push(Opaque { range, kind });
        }
    };
    let kind = node.kind();
    if kind.contains("comment") {
        // the parser may count the line break into a line comment
        let length = file.text_of(node).trim_end_matches(['\n', '\r']).len();
        push(
            node.start_byte()..node.start_byte() + length,
            OpaqueKind::Comment,
        );
        return;
    }
    if kind == "identifier" && file.text_of(node).starts_with('`') {
        push(node.byte_range(), OpaqueKind::Name);
        return;
    }
    let is_string = matches!(
        kind,
        "string_literal" | "multiline_string_literal" | "character_literal"
    );
    let mut cursor = node.walk();
    if !is_string {
        for child in node.children(&mut cursor) {
            collect(file, child, opaque);
        }
        return;
    }
    let is_raw = kind == "multiline_string_literal" && file.text_of(node).contains('\n');
    let text_kind = if is_raw {
        OpaqueKind::RawText
    } else {
        OpaqueKind::Text
    };
    let mut start = node.start_byte();
    for child in node.children(&mut cursor) {
        if child.kind() != "interpolation" {
            continue;
        }
        let text = start..child.start_byte();
        if !text.is_empty() {
            opaque.push(Opaque {
                range: text,
                kind: text_kind,
            });
        }
        collect(file, child, opaque);
        start = child.end_byte();
    }
    if start < node.end_byte() {
        opaque.push(Opaque {
            range: start..node.end_byte(),
            kind: text_kind,
        });
    }
}
