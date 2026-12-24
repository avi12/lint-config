//! Operators and chains of calls.

use super::super::contexts::Span;
use super::super::psi::{Kind, NodeId};
use super::Walk;

impl Walk<'_> {
    /// Whether `node` is the `?:` between two operands.
    fn is_elvis(&self, node: Option<NodeId>) -> bool {
        node.filter(|operator| self.tree.kind(*operator) == Kind::OperationReference)
            .and_then(|operator| self.tree.children(operator).next())
            .is_some_and(|token| self.tree.kind(token) == Kind::Elvis)
    }

    /// Operators nest to the left, so only the outermost of a run indents, and in a condition none does.
    pub(super) fn binary(&mut self, id: NodeId) -> Option<()> {
        let operator = self.tree.child(id, Kind::OperationReference);
        if self.is_in_condition(id) {
            let rest = Span {
                from: operator?,
                to: self.tree.last_leaf(id),
            };
            self.contexts.reopen_condition(rest, self.tree);
            let first = self.tree.children(id).next()?;
            self.open(first, self.indented());
            return Some(());
        }
        let is_outermost = self.tree.parent_kind(id) != Kind::BinaryExpression;
        if is_outermost || self.is_elvis(operator) {
            self.open(id, self.indented());
        }
        Some(())
    }

    fn is_in_condition(&self, id: NodeId) -> bool {
        std::iter::successors(self.tree.parent(id), |node| self.tree.parent(*node))
            .map(|node| self.tree.kind(node))
            .find(|kind| *kind != Kind::BinaryExpression)
            == Some(Kind::Condition)
    }

    /// Of a chain only the whole indents, and what comes after `?:`.
    pub(super) fn chain(&mut self, id: NodeId) -> Option<()> {
        let parent = self.tree.parent(id)?;
        let is_indexed =
            self.tree.kind(id) == Kind::DotQualified && self.tree.kind(parent) == Kind::ArrayAccess;
        let call = self
            .tree
            .parent(parent)
            .filter(|around| is_indexed && self.tree.kind(*around) == Kind::CallExpression);
        if let Some(call) = call {
            self.open_to(parent, self.tree.last_leaf(call), self.indented());
            return Some(());
        }
        let before = self
            .tree
            .siblings_before(id)
            .find(|sibling| self.tree.is_code(*sibling));
        let is_link = matches!(
            self.tree.kind(parent),
            Kind::DotQualified | Kind::SafeAccess
        );
        if self.is_elvis(before) || !is_link {
            self.open(id, self.indented());
        }
        Some(())
    }
}
