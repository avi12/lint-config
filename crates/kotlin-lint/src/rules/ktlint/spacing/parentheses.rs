//! `paren-spacing`: no spaces inside round brackets, nor before those of a list.

use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// Checks every round bracket of the file.
pub(super) fn check(tree: &Tree, report: &mut Report<'_>) {
    for bracket in tree
        .nodes()
        .filter(|node| matches!(node.kind(), Kind::LPar | Kind::RPar))
    {
        let (offset, place) = match (has_space_before(bracket), has_space_after(bracket)) {
            (true, true) => (bracket.start(), "around"),
            (true, false) => {
                let space = bracket.prev_leaf().unwrap_or(bracket);
                (space.start(), "before")
            }
            (false, true) => (bracket.end(), "after"),
            (false, false) => continue,
        };
        let symbol = bracket.text();
        report.report_at(offset, format!("Unexpected spacing {place} \"{symbol}\""));
    }
}

fn has_space_before(bracket: Psi<'_>) -> bool {
    let Some(space) = bracket.prev_leaf().filter(|leaf| leaf.is_space()) else {
        return false;
    };
    if space.is_newline_space() {
        return is_only_break_before(bracket);
    }
    if bracket.kind() == Kind::RPar {
        return space.prev().is_none_or(|open| open.kind() != Kind::LPar);
    }
    is_list_of_name(bracket, space)
}

/// Whether the line breaks right before the bracket and nowhere else since the opening one.
fn is_only_break_before(bracket: Psi<'_>) -> bool {
    let Some(space) = bracket.prev().filter(|space| space.is_newline_space()) else {
        return false;
    };
    let is_empty = space.prev().is_some_and(|open| open.kind() == Kind::LPar);
    let has_other_break = space
        .before()
        .take_while(|node| node.kind() != Kind::LPar)
        .any(Psi::has_newline);
    !is_empty && !has_other_break
}

/// Whether `space` parts the opening bracket of a list from the name, keyword or type it belongs to.
fn is_list_of_name(bracket: Psi<'_>, space: Psi<'_>) -> bool {
    let list = bracket.parent().filter(|list| {
        matches!(
            list.kind(),
            Kind::ValueParameterList | Kind::ValueArgumentList
        )
    });
    let owner = list.and_then(Psi::parent);
    let Some((owner, before)) = owner.zip(space.prev_leaf()) else {
        return false;
    };
    let is_after_name = before.kind() == Kind::Identifier && owner.kind() != Kind::FunctionType;
    let is_after_super_type = owner.kind() == Kind::SuperTypeCallEntry
        && space
            .prev()
            .is_some_and(|callee| callee.kind() == Kind::ConstructorCallee);
    is_after_name
        || is_after_super_type
        || before.kind() == Kind::SuperKeyword
        || before.is_in(Kind::PrimaryConstructor)
}

fn has_space_after(bracket: Psi<'_>) -> bool {
    if bracket.kind() == Kind::RPar {
        return false;
    }
    if is_only_break_after(bracket) {
        return true;
    }
    let Some(space) = bracket.next_leaf().filter(|leaf| leaf.is_space()) else {
        return false;
    };
    let next = space.next_leaf().map(Psi::kind);
    let is_before_comment = next.is_some_and(Kind::is_comment);
    !is_before_comment && (space.is_inline_space() || next == Some(Kind::RPar))
}

/// Whether the line breaks right after the bracket and between none of the parts up to the closing one.
fn is_only_break_after(bracket: Psi<'_>) -> bool {
    bracket.next().is_some_and(|space| {
        space.is_newline_space()
            && !space
                .after()
                .take_while(|node| node.kind() != Kind::RPar)
                .any(Psi::is_newline_space)
    })
}

/// `unnecessary-parentheses-before-trailing-lambda`: a call whose only argument is the lambda after it needs none.
pub(super) fn empty_before_lambda(tree: &Tree, report: &mut Report<'_>) {
    for list in tree.all(Kind::ValueArgumentList) {
        let is_empty = list
            .children()
            .all(|child| matches!(child.kind(), Kind::LPar | Kind::RPar));
        let is_before_lambda = list
            .next_code()
            .is_some_and(|next| next.kind() == Kind::LambdaArgument);
        // the brackets of `a()() { }` call what `a()` gave
        let is_after_call = list
            .prev_code()
            .is_some_and(|callee| callee.kind() == Kind::CallExpression);
        if is_empty && is_before_lambda && !is_after_call {
            report.report_at(
                list.start(),
                "Empty parentheses in function call followed by lambda are unnecessary",
            );
        }
    }
}
