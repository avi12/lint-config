//! `statement-wrapping`: each statement on a line of its own.

use crate::rules::Report;

use super::super::psi::{Kind, Psi, Tree};
use super::super::walk::has_parameter_list;

/// The rule `statement-wrapping`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    for node in tree.nodes() {
        match node.kind() {
            Kind::Block if node.is_in(Kind::FunctionLiteral) => {}
            Kind::Block | Kind::FunctionLiteral | Kind::ClassBody | Kind::When => {
                check_block(node, report);
            }
            Kind::Semicolon => check_semicolon(node, report),
            _ => {}
        }
    }
}

fn check_block(block: Psi<'_>, report: &mut Report<'_>) {
    let Some(lbrace) = block.child(Kind::LBrace) else {
        return;
    };
    let is_empty = lbrace
        .next_code_leaf()
        .is_some_and(|leaf| leaf.kind() == Kind::RBrace);
    if is_empty || is_simple_lambda(block) || is_enum_on_one_line(block) {
        return;
    }
    let opening = if has_parameter_list(block) {
        block.child(Kind::Arrow).unwrap_or(lbrace)
    } else {
        lbrace
    };
    let first = opening.next_code_leaf();
    if let Some(first) = first.filter(|first| !opening.has_newline_to(*first)) {
        report.report_at(
            first.start(),
            format!("Missing newline after '{}'", opening.text()),
        );
    }
    let Some(rbrace) = block.child(Kind::RBrace) else {
        return;
    };
    let last = rbrace.prev_code_leaf();
    if last.is_some_and(|last| !last.has_newline_to(rbrace)) {
        report.report_at(rbrace.start(), "Missing newline before '}'");
    }
}

/// Whether `block` is a lambda on one line with at most one statement.
fn is_simple_lambda(block: Psi<'_>) -> bool {
    let is_on_one_line = block.kind() == Kind::FunctionLiteral && !block.has_newline();
    is_on_one_line
        && block
            .child(Kind::Block)
            .is_none_or(|body| body.children().nth(1).is_none())
}

/// Whether `block` is the body of an enum class that stands on one line, its annotations aside.
fn is_enum_on_one_line(block: Psi<'_>) -> bool {
    let Some(class) = block.parent().filter(|parent| is_enum_class(*parent)) else {
        return false;
    };
    class
        .child(Kind::ModifierList)
        .and_then(|modifiers| {
            modifiers
                .children()
                .find(|child| child.kind() != Kind::AnnotationEntry && !child.is_space())
        })
        .is_some_and(|first| !first.has_newline_to(class))
}

/// Whether `node` is a class with the modifier `enum`.
pub(super) fn is_enum_class(node: Psi<'_>) -> bool {
    let is_class = node.kind() == Kind::Class;
    is_class
        && node
            .child(Kind::ModifierList)
            .is_some_and(|modifiers| modifiers.children().any(|child| child.text() == "enum"))
}

fn check_semicolon(semicolon: Psi<'_>, report: &mut Report<'_>) {
    let around = semicolon.prev_code_leaf().zip(semicolon.next_code_leaf());
    let Some((before, after)) = around else {
        return;
    };
    let closes_enum = before.is_in(Kind::EnumEntry) && after.kind() == Kind::RBrace;
    if !closes_enum && !before.has_newline_to(after) {
        report.report_at(semicolon.start() + 1, "Missing newline after ';'");
    }
}
