//! Whether the value of an expression is thrown away, told from where it stands.

use super::node::statements;
use crate::rules::psi::{Kind, Psi};

/// Whether nothing reads the value of `node`. A lambda's last statement is its value, so it counts as
/// read.
pub(super) fn is_discarded(node: Psi<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    match parent.kind() {
        Kind::Block => is_block_value_discarded(parent, node),
        Kind::Body => true,
        Kind::Then | Kind::Else => parent.parent().is_some_and(is_discarded),
        Kind::WhenEntry => {
            let is_result = node.before().any(|sibling| sibling.kind() == Kind::Arrow);
            is_result && parent.parent().is_some_and(is_discarded)
        }
        Kind::LabeledExpression | Kind::AnnotatedExpression => is_discarded(parent),
        _ => false,
    }
}

fn is_block_value_discarded(block: Psi<'_>, statement: Psi<'_>) -> bool {
    let Some(owner) = block.parent() else {
        return false;
    };
    let is_last = statements(block).last() == Some(statement);
    match owner.kind() {
        Kind::Fun
        | Kind::ClassInitializer
        | Kind::SecondaryConstructor
        | Kind::PropertyAccessor
        | Kind::Finally
        | Kind::Body => true,
        Kind::FunctionLiteral => !is_last,
        Kind::Then | Kind::Else | Kind::Catch | Kind::WhenEntry => {
            !is_last || owner.parent().is_some_and(is_discarded)
        }
        Kind::Try => !is_last || is_discarded(owner),
        _ => false,
    }
}
