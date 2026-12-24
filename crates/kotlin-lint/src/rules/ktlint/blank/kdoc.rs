//! `kdoc`: a `KDoc` stands at the start of a declaration it can document.

use crate::rules::Report;
use crate::rules::psi::{Kind, Tree};

const fn takes_doc(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Class
            | Kind::EnumEntry
            | Kind::Fun
            | Kind::ObjectDeclaration
            | Kind::Property
            | Kind::SecondaryConstructor
            | Kind::TypeAlias
            | Kind::ValueParameter
    )
}

/// Checks every `KDoc` of the file.
pub(super) fn placement(tree: &Tree, report: &mut Report<'_>) {
    for doc in tree.all(Kind::DocComment) {
        let Some(parent) = doc.parent() else {
            continue;
        };
        let kind = parent.kind();
        let can_document = takes_doc(kind);
        if can_document && doc.prev().is_none() {
            continue;
        }
        let message = if kind == Kind::File {
            "A dangling toplevel KDoc is not allowed".to_owned()
        } else {
            let place = if can_document {
                "allowed only at start of"
            } else {
                "not allowed inside"
            };
            format!("A KDoc is {place} '{}'", snake_case(kind))
        };
        report.report_at(doc.start(), message);
    }
}

/// Kotlin's own name of `kind`: `ClassBody` is `class_body`.
fn snake_case(kind: Kind) -> String {
    let mut name = String::new();
    for symbol in format!("{kind:?}").chars() {
        if symbol.is_ascii_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.push(symbol.to_ascii_lowercase());
    }
    name
}
