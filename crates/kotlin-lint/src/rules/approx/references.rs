//! The names the code of a file reads, for the rules about private declarations nothing uses.

use crate::rules::psi::{Kind, Psi, Tree};

/// The nodes whose identifier is a use of a name; everywhere else it declares one or is a label.
const REFERENCES: [Kind; 2] = [Kind::ReferenceExpression, Kind::OperationReference];

/// Every use of a name in `tree`, as the leaf that spells it.
pub(super) fn references(tree: &Tree) -> impl Iterator<Item = Psi<'_>> {
    tree.all(Kind::Identifier).filter(|leaf| {
        leaf.parent()
            .is_some_and(|parent| REFERENCES.contains(&parent.kind()))
    })
}

/// Whether the use stands in the package line or in an import.
pub(super) fn is_in_header(reference: Psi<'_>) -> bool {
    reference
        .ancestors()
        .any(|node| matches!(node.kind(), Kind::ImportList | Kind::PackageDirective))
}
