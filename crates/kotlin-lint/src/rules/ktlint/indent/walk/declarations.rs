//! Functions, classes, objects, constructors and their parameters.

use super::super::contexts::Shape;
use super::super::psi::{Kind, NodeId};
use super::super::table::Form;
use super::{CONSTRAINT_INDENT, Walk};

impl Walk<'_> {
    /// Opens the context of a declaration itself: its annotations and comments stand where it does.
    fn declaration(&mut self, id: NodeId, to: NodeId) {
        self.open_to(id, to, self.shape(Form::Flat));
    }

    pub(super) fn function(&mut self, id: NodeId) -> Option<()> {
        let mut to = self.tree.last_leaf(id);
        let body = self
            .tree
            .child(id, Kind::Assign)
            .or_else(|| self.tree.child(id, Kind::Block));
        if let Some(body) = body {
            to = self.open_part(body, to, self.indented())?;
        }
        if let Some(word) = self.tree.child(id, Kind::WhereWord) {
            let column = self.tree.line_indent(word) + self.tree.line_width(word);
            let indent = column.saturating_sub(self.tree.line_indent(id));
            to = self.constraints(word, Shape::even(indent))?;
        }
        if let Some(first_type) = self.tree.child(id, Kind::TypeReference) {
            let from = self.with_space_before(first_type);
            to = self.open_part(from, to, self.indented())?;
        }
        self.declaration(id, to);
        Some(())
    }

    pub(super) fn class(&mut self, id: NodeId) -> Option<()> {
        let mut to = self.tree.last_leaf(id);
        if let Some(word) = self.tree.child(id, Kind::WhereWord) {
            to = self.constraints(word, self.indented())?;
        }
        let constructor = self
            .tree
            .child(id, Kind::PrimaryConstructor)
            .filter(|found| self.tree.child(*found, Kind::ConstructorWord).is_some());
        let Some(constructor) = constructor else {
            return self.with_super_types(id, to);
        };
        let from = self.with_space_before(constructor);
        to = self.open_part(from, to, self.indented())?;
        self.declaration(id, to);
        Some(())
    }

    pub(super) fn object(&mut self, id: NodeId) -> Option<()> {
        self.with_super_types(id, self.tree.last_leaf(id))
    }

    /// Opens the contexts of the super types of `id` and of what stands before them.
    fn with_super_types(&mut self, id: NodeId, to: NodeId) -> Option<()> {
        let mut to = to;
        if let Some(list) = self.tree.child(id, Kind::SuperTypeList) {
            let from = self.with_space_before(list);
            to = self.open_part(from, self.tree.last_leaf(list), self.indented())?;
        }
        self.declaration(id, to);
        Some(())
    }

    /// Opens the context of the constraints after `word`.
    fn constraints(&mut self, word: NodeId, shape: Shape) -> Option<NodeId> {
        let list = self.tree.next_code_sibling(word)?;
        let from = self.with_space_before(word);
        self.open_part(from, self.tree.last_leaf(list), shape)
    }

    /// The first of the white space and comments right before `id`, or `id`.
    fn with_space_before(&self, id: NodeId) -> NodeId {
        std::iter::successors(Some(id), |node| {
            self.tree
                .previous_leaf(*node)
                .filter(|before| !self.tree.is_code(*before))
        })
        .last()
        .unwrap_or(id)
    }

    pub(super) fn where_word(&mut self, id: NodeId) {
        let is_first_on_line = self
            .tree
            .previous_leaf(id)
            .is_some_and(|before| self.tree.is_break(before));
        if !is_first_on_line {
            self.contexts.activate();
        }
        if let Some(list) = self.tree.next_code_sibling(id) {
            let end = self.tree.last_leaf(list);
            self.open_to(id, end, Shape::even(CONSTRAINT_INDENT));
        }
    }

    /// The super types after a constructor of several lines are indented once more.
    pub(super) fn super_types(&mut self, id: NodeId) {
        let is_after_comment = self
            .tree
            .siblings_before(id)
            .find(|sibling| self.tree.kind(*sibling) != Kind::Space)
            .is_some_and(|sibling| self.tree.kind(sibling).is_comment());
        let is_after_lines = self
            .tree
            .parent(id)
            .filter(|parent| self.tree.kind(*parent) == Kind::Class)
            .and_then(|class| self.tree.child(class, Kind::PrimaryConstructor))
            .is_some_and(|constructor| self.tree.text(constructor).contains('\n'));
        if is_after_lines && !is_after_comment {
            self.open(id, self.indented());
            self.contexts.activate();
        }
    }

    pub(super) fn secondary_constructor(&mut self, id: NodeId) -> Option<()> {
        let Some(call) = self.tree.child(id, Kind::DelegationCall) else {
            return Some(());
        };
        let to = self.open_part(call, self.tree.last_leaf(call), self.indented())?;
        let starts_with_other = Some(self.after_annotations(id)) != self.tree.next_leaf(id);
        if starts_with_other {
            self.declaration(id, to);
        }
        Some(())
    }

    pub(super) fn value_parameter(&mut self, id: NodeId) -> Option<()> {
        let mut to = self.tree.last_leaf(id);
        for part in [Kind::Assign, Kind::Colon] {
            if let Some(part) = self.tree.child(id, part) {
                to = self.open_part(part, to, self.indented())?;
            }
        }
        let from = self.after_annotations(id);
        let has_annotations = self.tree.children(id).next() != Some(from);
        let is_first = self
            .tree
            .parent(id)
            .and_then(|list| self.tree.child(list, Kind::ValueParameter))
            == Some(id);
        let is_on_first_line = is_first
            && !self
                .tree
                .siblings_before(id)
                .any(|sibling| self.tree.is_break(sibling));
        if has_annotations && is_on_first_line {
            self.open_to(from, to, self.indented());
        } else {
            self.declaration(id, to);
        }
        Some(())
    }

    /// The first node of the declaration `id` after its comments and annotations.
    fn after_annotations(&self, id: NodeId) -> NodeId {
        let first_code = |parent: NodeId| {
            self.tree.children(parent).find(|child| {
                self.tree.is_code(*child) && self.tree.kind(*child) != Kind::AnnotationEntry
            })
        };
        self.tree
            .child(id, Kind::ModifierList)
            .and_then(|list| first_code(list).or_else(|| self.tree.next_code_sibling(list)))
            .or_else(|| first_code(id))
            .unwrap_or(id)
    }
}
