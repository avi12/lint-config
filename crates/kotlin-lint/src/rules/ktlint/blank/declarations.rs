//! The blank lines before and between declarations.

use crate::rules::Report;
use crate::rules::format::layout::{advance, newlines};
use crate::rules::psi::{Kind, Psi, Tree};

/// What ktlint calls a declaration; an accessor is none.
const fn is_declaration(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Class
            | Kind::ObjectDeclaration
            | Kind::Fun
            | Kind::Property
            | Kind::TypeAlias
            | Kind::ClassInitializer
            | Kind::SecondaryConstructor
            | Kind::EnumEntry
    )
}

/// The declarations `blank-line-before-declaration` looks at.
const fn is_parted(kind: Kind) -> bool {
    matches!(
        kind,
        Kind::Class | Kind::ObjectDeclaration | Kind::Fun | Kind::Property | Kind::ClassInitializer
    )
}

const fn is_property_part(kind: Kind) -> bool {
    matches!(kind, Kind::Property | Kind::PropertyAccessor)
}

/// Whether whitespace opens with an empty line (`\n\n`; a line of spaces is not empty to ktlint).
fn opens_with_blank_line(space: &str) -> bool {
    let mut symbols = space.chars().filter(|symbol| *symbol != '\r');
    symbols.next() == Some('\n') && symbols.next() == Some('\n')
}

/// `blank-line-before-declaration`.
pub(super) fn blank_line_before(tree: &Tree, report: &mut Report<'_>) {
    for node in tree.nodes().filter(|node| is_parted(node.kind())) {
        let has_blank_line = node
            .prev_leaf()
            .is_none_or(|leaf| opens_with_blank_line(leaf.text()));
        if !has_blank_line && !is_let_off(node) {
            report.report_at(node.start(), "Expected a blank line for this declaration");
        }
    }
}

/// Whether the declaration needs no blank line wherever it stands.
fn is_let_off(node: Psi<'_>) -> bool {
    is_first_in_braces(node) || is_first_in_lambda(node) || is_let_off_by_kind(node)
}

fn is_first_in_braces(node: Psi<'_>) -> bool {
    let has_braces = node.is_in(Kind::ClassBody) || node.is_in(Kind::Block);
    has_braces && is_after(node, &[Kind::LBrace])
}

fn is_first_in_lambda(node: Psi<'_>) -> bool {
    let is_in_lambda = node
        .parent()
        .is_some_and(|block| block.kind() == Kind::Block && block.is_in(Kind::FunctionLiteral));
    is_in_lambda && node.prev().is_none()
}

fn is_after(node: Psi<'_>, kinds: &[Kind]) -> bool {
    node.prev_code()
        .is_some_and(|previous| kinds.contains(&previous.kind()))
}

fn is_let_off_by_kind(node: Psi<'_>) -> bool {
    match node.kind() {
        Kind::Property => {
            let is_consecutive = node.prev_code().is_some_and(|previous| {
                [Some(previous), previous.parent()]
                    .into_iter()
                    .flatten()
                    .any(|near| is_property_part(near.kind()))
            });
            is_consecutive || node.is_in(Kind::Block) || node.is_in(Kind::When)
        }
        Kind::Fun => {
            is_after(node, &[Kind::Assign, Kind::ReturnKeyword]) || node.is_in(Kind::ValueArgument)
        }
        Kind::ObjectDeclaration => node.is_in(Kind::ObjectLiteral),
        _ => false,
    }
}

/// `spacing-between-declarations-with-comments`.
pub(super) fn spacing_with_comments(tree: &Tree, report: &mut Report<'_>) {
    for node in tree.nodes().filter(|node| is_declaration(node.kind())) {
        let opens_with_comment = node
            .first_child()
            .is_some_and(|first| first.kind().is_comment());
        let is_after_declaration = node
            .prev_code()
            .is_some_and(|previous| is_declaration(previous.kind()));
        let has_blank_line = node
            .prev()
            .is_none_or(|space| space.is_space() && opens_with_blank_line(space.text()));
        if opens_with_comment && is_after_declaration && !has_blank_line {
            report.report_at(
                node.start(),
                "Declarations and declarations with comments should have an empty space between.",
            );
        }
    }
}

/// `spacing-between-declarations-with-annotations`.
pub(super) fn spacing_with_annotations(tree: &Tree, report: &mut Report<'_>) {
    let is_checked = |kind| is_declaration(kind) || kind == Kind::PropertyAccessor;
    for node in tree.nodes().filter(|node| is_checked(node.kind())) {
        let is_annotated = node
            .child(Kind::ModifierList)
            .is_some_and(|list| list.child(Kind::AnnotationEntry).is_some());
        let is_after_declaration = node
            .prev_code()
            .is_some_and(|previous| is_checked(previous.kind()));
        if !is_annotated || !is_after_declaration {
            continue;
        }
        let has_blank_line = node
            .leaves_before()
            .take_while(|leaf| !leaf.is_code())
            .any(|leaf| leaf.is_space() && newlines(leaf.text()) > 1);
        let space = node
            .prev_code_leaf()
            .and_then(|code| code.leaves_after().find(|leaf| leaf.is_space()));
        if let Some(space) = space.filter(|_| !has_blank_line) {
            report.report_at(
                advance(tree.text(), space.start(), 1),
                "Declarations and declarations with annotations should have an empty space between.",
            );
        }
    }
}
