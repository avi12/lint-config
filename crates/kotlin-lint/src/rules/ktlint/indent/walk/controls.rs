//! Braces, `if`, `when` and loops.

use super::super::contexts::{Shape, Span};
use super::super::psi::{Kind, NodeId};
use super::super::table::Form;
use super::Walk;

impl Walk<'_> {
    pub(super) fn if_expression(&mut self, id: NodeId) -> Option<()> {
        let mut to = self.tree.last_leaf(id);
        if let Some(other) = self.tree.child(id, Kind::Else) {
            to = self.open_part(other, to, self.indented())?;
        }
        let after_then = self
            .tree
            .child(id, Kind::Then)
            .and_then(|then| self.tree.next_leaf(self.tree.last_leaf(then)));
        if let Some(after) = after_then {
            to = self.open_part(after, to, self.shape(Form::Flat))?;
        }
        let after_condition = self
            .tree
            .child(id, Kind::RightParen)
            .and_then(|end| self.tree.next_code_leaf(end));
        if let Some(after) = after_condition {
            to = self.open_part(after, to, self.indented())?;
        }
        self.open_to(id, to, self.hanging());
        Some(())
    }

    pub(super) fn left_brace(&mut self, id: NodeId) -> Option<()> {
        let end = self
            .tree
            .siblings_after(id)
            .find(|sibling| self.tree.kind(*sibling) == Kind::RightBrace)?;
        self.open_to(id, end, Shape::braced(self.settings.size));
        let arrow = self
            .tree
            .parent(id)
            .filter(|parent| self.tree.kind(*parent) == Kind::FunctionLiteral)
            .and_then(|literal| self.tree.child(literal, Kind::Arrow));
        if let Some(arrow) = arrow {
            self.open_to(arrow, end, self.hanging());
            let last_parameter = self.tree.previous_code_leaf(arrow)?;
            let parameters = Shape::even(self.lambda_parameter_indent(arrow)?);
            self.open_to(id, last_parameter, parameters);
        }
        Some(())
    }

    /// One indent when the parameters start on a line of their own, else up to the column of the first.
    fn lambda_parameter_indent(&self, arrow: NodeId) -> Option<usize> {
        const BRACE_AND_SPACE: usize = "{ ".len();
        let literal = self.tree.parent(arrow)?;
        let is_on_own_line = self
            .tree
            .child(literal, Kind::ValueParameterList)
            .is_some_and(|list| {
                self.tree
                    .siblings_before(list)
                    .any(|sibling| self.tree.text(sibling).contains('\n'))
            });
        if is_on_own_line {
            return Some(self.settings.size);
        }
        let is_in_call = std::iter::successors(Some(literal), |node| self.tree.parent(*node))
            .any(|node| self.tree.kind(node) == Kind::CallExpression);
        Some(if is_in_call {
            self.tree.line_width(literal) + BRACE_AND_SPACE
        } else {
            self.settings.size * 2
        })
    }

    /// The parenthesis before a condition.
    pub(super) fn condition(&mut self, id: NodeId) -> Option<()> {
        let condition = self
            .tree
            .next_code_sibling(id)
            .filter(|next| self.tree.kind(*next) == Kind::Condition);
        if let Some(condition) = condition {
            let span = Span {
                from: self.tree.next_leaf(id)?,
                to: self.tree.last_leaf(condition),
            };
            let outer = self.contexts.current() + self.settings.size;
            self.contexts.open_from(span, Shape::even(0), outer);
        }
        Some(())
    }

    pub(super) fn when(&mut self, id: NodeId) -> Option<()> {
        let mut to = self.tree.last_leaf(id);
        if let Some(start) = self.tree.child(id, Kind::LeftParen) {
            let end = self.tree.child(id, Kind::RightParen)?;
            to = self.open_part(start, end, self.hanging())?;
        }
        self.open_to(id, to, self.indented());
        Some(())
    }

    pub(super) fn when_entry(&mut self, id: NodeId) -> Option<()> {
        let Some(arrow) = self.tree.child(id, Kind::Arrow) else {
            return Some(());
        };
        let break_before = self
            .tree
            .siblings_before(arrow)
            .find(|sibling| !self.tree.kind(*sibling).is_comment())
            .filter(|sibling| self.settings.has_indented_arrows && self.tree.is_break(*sibling));
        let conditions_end = match break_before {
            Some(space) => self.tree.previous_leaf(space)?,
            None => arrow,
        };
        let body = self.tree.next_leaf(arrow)?;
        self.open_to(body, self.tree.last_leaf(id), self.indented());
        self.open_to(id, conditions_end, self.shape(Form::Flat));
        Some(())
    }

    pub(super) fn conditional_loop(&mut self, id: NodeId) {
        let body = self.tree.child(id, Kind::Body).filter(|body| {
            self.tree
                .next_code_leaf(*body)
                .is_none_or(|leaf| self.tree.kind(leaf) != Kind::LeftBrace)
        });
        if let Some(body) = body {
            self.open(body, self.indented());
        }
        if let Some(condition) = self.tree.child(id, Kind::Condition) {
            self.open(condition, self.indented());
        }
    }
}
