//! The finished tree: every node in one list, in reading order.

use super::kind::Kind;

/// The place of a node in the list; the nodes inside it follow it.
pub(in crate::rules::ktlint::indent) type NodeId = usize;

/// A token or an element.
#[derive(Clone, Copy, Debug)]
pub(super) struct Node {
    pub(super) kind: Kind,
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) parent: Option<NodeId>,
    /// The sibling before it.
    pub(super) before: Option<NodeId>,
    /// One past the last node inside it.
    pub(super) past: NodeId,
}

/// A file as nested elements and tokens.
pub(in crate::rules::ktlint::indent) struct Tree<'src> {
    pub(super) text: &'src str,
    pub(super) nodes: Vec<Node>,
}

impl<'src> Tree<'src> {
    fn node(&self, id: NodeId) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// How many nodes there are; the ids run from 0 up to it.
    pub(in crate::rules::ktlint::indent) fn len(&self) -> usize {
        self.nodes.len()
    }

    /// What `id` is.
    pub(in crate::rules::ktlint::indent) fn kind(&self, id: NodeId) -> Kind {
        self.node(id).map_or(Kind::End, |node| node.kind)
    }

    /// Where `id` starts, in bytes.
    pub(in crate::rules::ktlint::indent) fn start(&self, id: NodeId) -> usize {
        self.node(id).map_or(0, |node| node.start)
    }

    /// The source text of `id`.
    pub(in crate::rules::ktlint::indent) fn text(&self, id: NodeId) -> &'src str {
        self.node(id)
            .and_then(|node| self.text.get(node.start..node.end))
            .unwrap_or_default()
    }

    /// The element `id` is directly in.
    pub(in crate::rules::ktlint::indent) fn parent(&self, id: NodeId) -> Option<NodeId> {
        self.node(id)?.parent
    }

    /// The kind of the element `id` is directly in; `End` for the file.
    pub(in crate::rules::ktlint::indent) fn parent_kind(&self, id: NodeId) -> Kind {
        self.parent(id)
            .map_or(Kind::End, |parent| self.kind(parent))
    }

    /// One past the last node inside `id`.
    pub(in crate::rules::ktlint::indent) fn past(&self, id: NodeId) -> NodeId {
        self.node(id).map_or(id + 1, |node| node.past)
    }

    fn is_leaf(&self, id: NodeId) -> bool {
        self.past(id) == id + 1
    }

    fn is_filled_leaf(&self, id: NodeId) -> bool {
        self.is_leaf(id) && self.node(id).is_some_and(|node| node.end > node.start)
    }

    /// The first token of `id`, or itself when nothing is in it.
    pub(in crate::rules::ktlint::indent) fn first_leaf(&self, id: NodeId) -> NodeId {
        (id..self.past(id))
            .find(|inner| self.is_leaf(*inner))
            .unwrap_or(id)
    }

    /// The last token of `id`, or itself when nothing is in it.
    pub(in crate::rules::ktlint::indent) fn last_leaf(&self, id: NodeId) -> NodeId {
        self.past(id) - 1
    }

    /// The first token after the start of `id`: one of its own when it has any.
    pub(in crate::rules::ktlint::indent) fn next_leaf(&self, id: NodeId) -> Option<NodeId> {
        (id + 1..self.len()).find(|next| self.is_filled_leaf(*next))
    }

    /// The token before `id`.
    pub(in crate::rules::ktlint::indent) fn previous_leaf(&self, id: NodeId) -> Option<NodeId> {
        (0..id).rev().find(|before| self.is_filled_leaf(*before))
    }

    /// Whether `id` is neither white space nor a comment.
    pub(in crate::rules::ktlint::indent) fn is_code(&self, id: NodeId) -> bool {
        let kind = self.kind(id);
        kind != Kind::Space && !kind.is_comment()
    }

    /// The first token of code after the start of `id`.
    pub(in crate::rules::ktlint::indent) fn next_code_leaf(&self, id: NodeId) -> Option<NodeId> {
        (id + 1..self.len()).find(|next| self.is_filled_leaf(*next) && self.is_code(*next))
    }

    /// The token of code before `id`.
    pub(in crate::rules::ktlint::indent) fn previous_code_leaf(
        &self,
        id: NodeId,
    ) -> Option<NodeId> {
        (0..id)
            .rev()
            .find(|before| self.is_filled_leaf(*before) && self.is_code(*before))
    }

    /// The nodes directly in `id`, in order.
    pub(in crate::rules::ktlint::indent) fn children(
        &self,
        id: NodeId,
    ) -> impl Iterator<Item = NodeId> + '_ {
        let past = self.past(id);
        let first = Some(id + 1).filter(|child| *child < past);
        std::iter::successors(first, move |child| {
            Some(self.past(*child)).filter(|next| *next < past)
        })
    }

    /// The first node directly in `id` that is a `kind`.
    pub(in crate::rules::ktlint::indent) fn child(&self, id: NodeId, kind: Kind) -> Option<NodeId> {
        self.children(id).find(|child| self.kind(*child) == kind)
    }

    /// The siblings before `id`, the nearest first.
    pub(in crate::rules::ktlint::indent) fn siblings_before(
        &self,
        id: NodeId,
    ) -> impl Iterator<Item = NodeId> + '_ {
        std::iter::successors(self.sibling_before(id), |sibling| {
            self.sibling_before(*sibling)
        })
    }

    fn sibling_before(&self, id: NodeId) -> Option<NodeId> {
        self.node(id)?.before
    }

    /// The siblings after `id`, in order.
    pub(in crate::rules::ktlint::indent) fn siblings_after(
        &self,
        id: NodeId,
    ) -> impl Iterator<Item = NodeId> + '_ {
        let past = self.parent(id).map_or(0, |parent| self.past(parent));
        let after = move |node: &NodeId| Some(self.past(*node)).filter(|next| *next < past);
        std::iter::successors(after(&id), after)
    }

    /// The next sibling that is code.
    pub(in crate::rules::ktlint::indent) fn next_code_sibling(&self, id: NodeId) -> Option<NodeId> {
        self.siblings_after(id)
            .find(|sibling| self.is_code(*sibling))
    }

    /// Whether `id` is white space that ends a line.
    pub(in crate::rules::ktlint::indent) fn is_break(&self, id: NodeId) -> bool {
        self.kind(id) == Kind::Space && self.text(id).contains('\n')
    }

    /// The characters `id`'s line starts with, up to its first token.
    pub(in crate::rules::ktlint::indent) fn line_indent(&self, id: NodeId) -> usize {
        (0..id)
            .rev()
            .find(|before| self.is_break(*before))
            .and_then(|space| self.text(space).rsplit('\n').next())
            .map_or(0, |indent| indent.chars().count())
    }

    /// The characters of the tokens before `id` on its line, without the white space it starts with.
    pub(in crate::rules::ktlint::indent) fn line_width(&self, id: NodeId) -> usize {
        (0..id)
            .rev()
            .filter(|before| self.is_filled_leaf(*before))
            .take_while(|before| !self.is_break(*before))
            .map(|before| self.text(before).chars().count())
            .sum()
    }
}
