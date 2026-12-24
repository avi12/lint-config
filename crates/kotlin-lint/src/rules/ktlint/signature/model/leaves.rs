//! The file as the flat list of leaves ktlint walks: words, punctuation, white space, comments and pieces of strings.
//!
//! Headers are read from this list rather than from the tree, which misreads damaged and rare code.

use super::lexer;

/// What a leaf is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Kind {
    /// A run of blanks and line breaks.
    White,
    /// A `//` comment.
    LineComment,
    /// A `/* */` comment.
    BlockComment,
    /// A `/** */` comment.
    Doc,
    /// A name or a keyword, in backticks or not.
    Word,
    /// A number, or a piece of a string or character literal.
    Literal,
    /// An operator or a bracket.
    Punct,
}

/// One leaf and its place in the file.
#[derive(Clone, Copy, Debug)]
pub(super) struct Leaf {
    /// What it is.
    pub(super) kind: Kind,
    /// Its first byte.
    pub(super) start: usize,
    /// The byte after its last.
    pub(super) end: usize,
    /// For a bracket, the index of the one it pairs with.
    pub(super) partner: Option<usize>,
    /// The index of the innermost bracket open around it.
    pub(super) outer: Option<usize>,
}

/// The leaves of one file, with the text they are read from. Every position below is an index into the list.
pub(in super::super) struct Leaves {
    text: String,
    list: Vec<Leaf>,
}

impl Leaves {
    /// Splits `text` into leaves.
    pub(super) fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            list: lexer::split(text),
        }
    }

    /// The text the leaves were read from.
    pub(super) fn source(&self) -> &str {
        &self.text
    }

    /// How many leaves there are.
    pub(in super::super) fn len(&self) -> usize {
        self.list.len()
    }

    fn get(&self, index: usize) -> Option<&Leaf> {
        self.list.get(index)
    }

    /// The kind of the leaf, `None` past the end.
    pub(in super::super) fn kind(&self, index: usize) -> Option<Kind> {
        self.get(index).map(|leaf| leaf.kind)
    }

    /// The text of the leaf, empty past the end.
    pub(in super::super) fn text(&self, index: usize) -> &str {
        self.get(index)
            .and_then(|leaf| self.text.get(leaf.start..leaf.end))
            .unwrap_or_default()
    }

    /// The text of the leaves `start..end`, with `\n` alone as line break.
    pub(in super::super) fn joined(&self, start: usize, end: usize) -> String {
        let from = self.offset(start);
        let to = self.offset(end);
        self.text
            .get(from..to)
            .unwrap_or_default()
            .replace('\r', "")
    }

    /// The first byte of the leaf, or the end of the file.
    pub(in super::super) fn offset(&self, index: usize) -> usize {
        self.get(index).map_or(self.text.len(), |leaf| leaf.start)
    }

    /// The first leaf at or after the byte `offset`.
    pub(super) fn index_at(&self, offset: usize) -> usize {
        self.list.partition_point(|leaf| leaf.start < offset)
    }

    /// Whether the leaf is code reading exactly `word`.
    pub(in super::super) fn is_text(&self, index: usize, word: &str) -> bool {
        matches!(self.kind(index), Some(Kind::Word | Kind::Punct)) && self.text(index) == word
    }

    /// Whether the leaf is a name or a keyword.
    pub(in super::super) fn is_word(&self, index: usize) -> bool {
        self.kind(index) == Some(Kind::Word)
    }

    /// Whether the leaf is white space.
    pub(in super::super) fn is_white(&self, index: usize) -> bool {
        self.kind(index) == Some(Kind::White)
    }

    /// Whether the leaf is a comment of any kind.
    pub(in super::super) fn is_comment(&self, index: usize) -> bool {
        matches!(
            self.kind(index),
            Some(Kind::LineComment | Kind::BlockComment | Kind::Doc)
        )
    }

    /// Whether the leaf is white space with a line break.
    pub(in super::super) fn is_line_break(&self, index: usize) -> bool {
        self.is_white(index) && self.text(index).contains('\n')
    }

    /// The bracket that pairs with the one at `index`.
    pub(in super::super) fn partner(&self, index: usize) -> Option<usize> {
        self.get(index).and_then(|leaf| leaf.partner)
    }

    /// The innermost bracket open around the leaf.
    pub(in super::super) fn outer(&self, index: usize) -> Option<usize> {
        self.get(index).and_then(|leaf| leaf.outer)
    }

    /// The first code leaf at or after `index`; the number of leaves when there is none.
    pub(in super::super) fn code_at(&self, index: usize) -> usize {
        (index..self.len())
            .find(|&next| !self.is_white(next) && !self.is_comment(next))
            .unwrap_or(self.len())
    }

    /// The first code leaf after `index`.
    pub(in super::super) fn next_code(&self, index: usize) -> usize {
        self.code_at(index + 1)
    }

    /// The last code leaf before `index`.
    pub(in super::super) fn prev_code(&self, index: usize) -> Option<usize> {
        (0..index)
            .rev()
            .find(|&before| !self.is_white(before) && !self.is_comment(before))
    }

    /// Whether a line break stands somewhere in `start..end`, inside comments and strings too.
    pub(in super::super) fn spans_lines(&self, start: usize, end: usize) -> bool {
        (start..end).any(|index| self.text(index).contains('\n'))
    }

    /// The length ktlint counts for the leaves `start..end`.
    pub(in super::super) fn width(&self, start: usize, end: usize) -> usize {
        (start..end).map(|index| width_of(self.text(index))).sum()
    }

    /// The white space right before `index`, when there is some.
    pub(in super::super) fn white_before(&self, index: usize) -> Option<usize> {
        index.checked_sub(1).filter(|&before| self.is_white(before))
    }

    /// Whether the leaf right before `index` is white space with a line break.
    pub(in super::super) fn is_first_on_line(&self, index: usize) -> bool {
        self.white_before(index)
            .is_some_and(|before| self.is_line_break(before))
    }

    /// The indent of the line that `index` stands on, as ktlint reads it: what follows the last line break of the
    /// closest white space that has one.
    pub(in super::super) fn indent_of(&self, index: usize) -> &str {
        (0..index)
            .rev()
            .find(|&before| self.is_line_break(before))
            .and_then(|before| self.text(before).rsplit('\n').next())
            .unwrap_or_default()
    }

    /// Whether the leaf is the `@` of an annotation (not of a label).
    pub(in super::super) fn is_annotation(&self, index: usize) -> bool {
        let is_label = index
            .checked_sub(1)
            .is_some_and(|before| self.is_word(before));
        let is_followed = self.is_word(index + 1) || self.is_text(index + 1, "[");
        self.is_text(index, "@") && !is_label && is_followed
    }
}

/// The length of `text` in the UTF-16 units ktlint counts, line breaks being one.
pub(in super::super) fn width_of(text: &str) -> usize {
    text.chars()
        .filter(|&symbol| symbol != '\r')
        .map(char::len_utf16)
        .sum()
}
