//! A Kotlin file as the tree ktlint sees: every character, spaces and comments too, belongs to a leaf.

use super::kind::Kind;

/// A node's place; links are indices into the tree's nodes, which stand in document order.
#[derive(Clone, Copy, Debug)]
struct Node {
    kind: Kind,
    start: usize,
    end: usize,
    parent: Option<usize>,
    prev: Option<usize>,
    next: Option<usize>,
    first: Option<usize>,
    last: Option<usize>,
    /// The leaves under it (or itself): the first, and the one after the last.
    leaf_from: usize,
    leaf_to: usize,
}

/// The nodes of one file.
#[derive(Debug, Default)]
pub(in crate::rules::ktlint::wrap) struct Tree {
    text: String,
    nodes: Vec<Node>,
    leaves: Vec<usize>,
    /// Where the line breaks are.
    newlines: Vec<usize>,
}

impl Tree {
    /// A tree of `text` without nodes.
    pub(super) fn new(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            newlines: text.match_indices('\n').map(|(index, _)| index).collect(),
            ..Self::default()
        }
    }

    /// The text the tree was made of.
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    /// Adds a node as the last child of `parent`.
    pub(super) fn push(&mut self, kind: Kind, parent: Option<usize>) -> usize {
        let id = self.nodes.len();
        let prev = parent
            .and_then(|above| self.nodes.get(above))
            .and_then(|above| above.last);
        self.nodes.push(Node {
            kind,
            start: 0,
            end: 0,
            parent,
            prev,
            next: None,
            first: None,
            last: None,
            leaf_from: self.leaves.len(),
            leaf_to: self.leaves.len(),
        });
        if let Some(before) = prev.and_then(|before| self.nodes.get_mut(before)) {
            before.next = Some(id);
        }
        if let Some(above) = parent.and_then(|above| self.nodes.get_mut(above)) {
            above.first.get_or_insert(id);
            above.last = Some(id);
        }
        id
    }

    /// Gives the leaf `id` its bytes.
    pub(super) fn finish_leaf(&mut self, id: usize, start: usize, end: usize) {
        self.leaves.push(id);
        if let Some(leaf) = self.nodes.get_mut(id) {
            leaf.start = start;
            leaf.end = end;
            leaf.leaf_to = leaf.leaf_from + 1;
        }
    }

    /// Fits the composite `id` around its children; gives its parent.
    pub(super) fn finish(&mut self, id: usize) -> Option<usize> {
        let leaf_to = self.leaves.len();
        let edge = |link: Option<usize>| link.and_then(|child| self.nodes.get(child)).copied();
        let node = self.nodes.get(id).copied()?;
        let start = edge(node.first).map_or(0, |child| child.start);
        let end = edge(node.last).map_or(start, |child| child.end);
        let composite = self.nodes.get_mut(id)?;
        composite.start = start;
        composite.end = end;
        composite.leaf_to = leaf_to;
        composite.parent
    }

    /// Every node in document order, parents before children.
    pub(in crate::rules::ktlint::wrap) fn nodes(&self) -> impl Iterator<Item = Psi<'_>> {
        self.nodes.iter().enumerate().map(|(id, node)| Psi {
            tree: self,
            node,
            id,
        })
    }

    /// Every node of `kind` in document order.
    pub(in crate::rules::ktlint::wrap) fn all(&self, kind: Kind) -> impl Iterator<Item = Psi<'_>> {
        self.nodes().filter(move |node| node.kind() == kind)
    }

    /// Whether a line break stands in the bytes `start..end`.
    pub(in crate::rules::ktlint::wrap) fn has_newline(&self, start: usize, end: usize) -> bool {
        let index = self.newlines.partition_point(|newline| *newline < start);
        self.newlines
            .get(index)
            .is_some_and(|newline| *newline < end)
    }

    /// The text of the bytes `start..end`.
    pub(in crate::rules::ktlint::wrap) fn slice(&self, start: usize, end: usize) -> &str {
        self.text.get(start..end).unwrap_or_default()
    }

    fn node_at(&self, id: Option<usize>) -> Option<Psi<'_>> {
        let id = id?;
        let node = self.nodes.get(id)?;
        Some(Psi {
            tree: self,
            node,
            id,
        })
    }

    fn leaf(&self, index: usize) -> Option<Psi<'_>> {
        self.node_at(self.leaves.get(index).copied())
    }
}

/// A node of a [`Tree`]; its walks are named after ktlint's own.
#[derive(Clone, Copy, Debug)]
pub(in crate::rules::ktlint::wrap) struct Psi<'t> {
    tree: &'t Tree,
    node: &'t Node,
    id: usize,
}

impl PartialEq for Psi<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl<'t> Psi<'t> {
    pub(in crate::rules::ktlint::wrap) fn tree(self) -> &'t Tree {
        self.tree
    }

    pub(in crate::rules::ktlint::wrap) fn kind(self) -> Kind {
        self.node.kind
    }

    pub(in crate::rules::ktlint::wrap) fn start(self) -> usize {
        self.node.start
    }

    pub(in crate::rules::ktlint::wrap) fn end(self) -> usize {
        self.node.end
    }

    pub(in crate::rules::ktlint::wrap) fn text(self) -> &'t str {
        self.tree.slice(self.node.start, self.node.end)
    }

    pub(in crate::rules::ktlint::wrap) fn parent(self) -> Option<Self> {
        self.tree.node_at(self.node.parent)
    }

    pub(in crate::rules::ktlint::wrap) fn first_child(self) -> Option<Self> {
        self.tree.node_at(self.node.first)
    }

    pub(in crate::rules::ktlint::wrap) fn last_child(self) -> Option<Self> {
        self.tree.node_at(self.node.last)
    }

    pub(in crate::rules::ktlint::wrap) fn prev(self) -> Option<Self> {
        self.tree.node_at(self.node.prev)
    }

    pub(in crate::rules::ktlint::wrap) fn next(self) -> Option<Self> {
        self.tree.node_at(self.node.next)
    }

    /// The siblings before it, the closest first.
    pub(in crate::rules::ktlint::wrap) fn before(self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.prev(), |node| node.prev())
    }

    /// The siblings after it.
    pub(in crate::rules::ktlint::wrap) fn after(self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.next(), |node| node.next())
    }

    pub(in crate::rules::ktlint::wrap) fn children(self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.first_child(), |node| node.next())
    }

    /// The first child of `kind`.
    pub(in crate::rules::ktlint::wrap) fn child(self, kind: Kind) -> Option<Self> {
        self.children().find(|child| child.kind() == kind)
    }

    /// The nodes around it, the closest first.
    pub(in crate::rules::ktlint::wrap) fn ancestors(self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.parent(), |node| node.parent())
    }

    /// Whether its parent is of `kind`.
    pub(in crate::rules::ktlint::wrap) fn is_in(self, kind: Kind) -> bool {
        self.parent().is_some_and(|parent| parent.kind() == kind)
    }

    pub(in crate::rules::ktlint::wrap) fn is_leaf(self) -> bool {
        self.node.first.is_none()
    }

    pub(in crate::rules::ktlint::wrap) fn is_space(self) -> bool {
        self.kind() == Kind::Whitespace
    }

    pub(in crate::rules::ktlint::wrap) fn is_code(self) -> bool {
        !self.is_space() && !self.kind().is_comment()
    }

    /// Whether its text holds a line break.
    pub(in crate::rules::ktlint::wrap) fn has_newline(self) -> bool {
        self.tree.has_newline(self.start(), self.end())
    }

    pub(in crate::rules::ktlint::wrap) fn is_newline_space(self) -> bool {
        self.is_space() && self.has_newline()
    }

    /// Whether it is white space that stays on its line.
    pub(in crate::rules::ktlint::wrap) fn is_inline_space(self) -> bool {
        self.is_space() && !self.has_newline()
    }

    pub(in crate::rules::ktlint::wrap) fn first_leaf(self) -> Self {
        self.tree.leaf(self.node.leaf_from).unwrap_or(self)
    }

    pub(in crate::rules::ktlint::wrap) fn last_leaf(self) -> Self {
        self.node
            .leaf_to
            .checked_sub(1)
            .and_then(|index| self.tree.leaf(index))
            .unwrap_or(self)
    }

    /// The leaf before it.
    pub(in crate::rules::ktlint::wrap) fn prev_leaf(self) -> Option<Self> {
        self.tree.leaf(self.node.leaf_from.checked_sub(1)?)
    }

    /// The leaf after it (after all of it, for a composite).
    pub(in crate::rules::ktlint::wrap) fn next_leaf(self) -> Option<Self> {
        self.tree.leaf(self.node.leaf_to)
    }

    /// The leaves before it, the closest first.
    pub(in crate::rules::ktlint::wrap) fn leaves_before(self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.prev_leaf(), |leaf| leaf.prev_leaf())
    }

    /// The leaves after it.
    pub(in crate::rules::ktlint::wrap) fn leaves_after(self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.next_leaf(), |leaf| leaf.next_leaf())
    }

    /// Its own first leaf and all after that.
    pub(in crate::rules::ktlint::wrap) fn leaves_from(self) -> impl Iterator<Item = Self> {
        std::iter::successors(Some(self.first_leaf()), |leaf| leaf.next_leaf())
    }

    pub(in crate::rules::ktlint::wrap) fn prev_code_leaf(self) -> Option<Self> {
        self.leaves_before().find(|leaf| leaf.is_code())
    }

    pub(in crate::rules::ktlint::wrap) fn next_code_leaf(self) -> Option<Self> {
        self.leaves_after().find(|leaf| leaf.is_code())
    }

    pub(in crate::rules::ktlint::wrap) fn prev_code(self) -> Option<Self> {
        self.before().find(|node| node.is_code())
    }

    pub(in crate::rules::ktlint::wrap) fn next_code(self) -> Option<Self> {
        self.after().find(|node| node.is_code())
    }

    /// Whether a line break directly comes before it.
    pub(in crate::rules::ktlint::wrap) fn starts_line(self) -> bool {
        self.prev_leaf().is_some_and(Self::is_newline_space)
    }

    /// Whether a line break directly comes after it.
    pub(in crate::rules::ktlint::wrap) fn ends_line(self) -> bool {
        self.next_leaf().is_some_and(Self::is_newline_space)
    }

    /// Whether a line break stands anywhere from its start to the end of `last`.
    pub(in crate::rules::ktlint::wrap) fn has_newline_to(self, last: Self) -> bool {
        self.tree.has_newline(self.start(), last.end())
    }
}
