//! `no-semi`: no semicolon where a line break does, and a space after one that is needed.

use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// Checks every semicolon of the file.
pub(super) fn check(tree: &Tree, report: &mut Report<'_>) {
    for semicolon in tree.all(Kind::Semicolon) {
        let next = semicolon.next_leaf();
        if is_break_enough(next) && !is_needed(semicolon) {
            report.report_at(semicolon.start(), "Unnecessary semicolon");
            continue;
        }
        let is_spaced = next.is_some_and(Psi::is_space);
        if !is_spaced && !semicolon.starts_line() {
            report.report_at(semicolon.end(), "Missing spacing after \";\"");
        }
    }
}

/// Whether what follows the semicolon parts it from the next statement: a line break or the end of the file. A `{`
/// would become the lambda of a call.
fn is_break_enough(next: Option<Psi<'_>>) -> bool {
    let Some(space) = next else {
        return true;
    };
    if !space.is_space() {
        return false;
    }
    let is_in_annotation = |leaf: Psi<'_>| {
        leaf.ancestors()
            .any(|above| above.kind() == Kind::AnnotationEntry)
    };
    space
        .leaves_after()
        .find(|leaf| leaf.is_code() && !is_in_annotation(*leaf))
        .is_none_or(|code| space.has_newline() && code.kind() != Kind::LBrace)
}

/// Whether the code before the semicolon needs it: a loop or an `if` without a body, a bare `companion object`, or
/// the end of the entries of an enum class that has more to say.
fn is_needed(semicolon: Psi<'_>) -> bool {
    let previous = semicolon.prev_code_leaf();
    let is_after_object = previous.is_some_and(|leaf| leaf.kind() == Kind::ObjectKeyword);
    let is_after_header = previous.and_then(Psi::parent).is_some_and(is_without_body);
    is_after_object || is_after_header || closes_enum_entries(semicolon)
}

fn is_without_body(node: Psi<'_>) -> bool {
    let body = match node.kind() {
        Kind::While | Kind::For => Kind::Body,
        Kind::IfExpression => Kind::Then,
        _ => return false,
    };
    node.child(body)
        .is_none_or(|body| body.first_child().is_none())
}

/// Whether the semicolon ends the entries of an enum class, be there any or not, and something follows it there.
fn closes_enum_entries(semicolon: Psi<'_>) -> bool {
    let body = semicolon
        .ancestors()
        .find(|above| above.kind() == Kind::ClassBody);
    let is_last = body
        .and_then(|body| body.last_leaf().prev_code_leaf())
        .is_some_and(|last| last == semicolon);
    if is_last {
        return false;
    }
    semicolon.is_in(Kind::EnumEntry) || body.is_some_and(|body| is_without_entries(body, semicolon))
}

/// Whether `semicolon` is the first thing in the `body` of an enum class.
fn is_without_entries(body: Psi<'_>, semicolon: Psi<'_>) -> bool {
    let is_first = body.first_child().and_then(Psi::next_code) == Some(semicolon);
    let is_enum = body
        .parent()
        .and_then(|class| class.child(Kind::ModifierList))
        .is_some_and(|list| list.children().any(|modifier| modifier.text() == "enum"));
    is_first && is_enum
}
