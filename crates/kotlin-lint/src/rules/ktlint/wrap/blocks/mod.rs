//! Rules about line breaks around and between the statements, entries and members of a block.

mod arrows;
mod braces;
mod brackets;
mod enums;
mod lists;
mod statements;
mod whens;

pub(super) use enums::check as check_enums;
pub(super) use statements::check as check_statements;
pub(super) use whens::check as check_whens;

use crate::rules::Report;

use super::walk::offset_before;
use crate::rules::psi::{Kind, Psi, Tree};

/// The kinds of the opening brackets, each with its closing one.
const BRACKETS: [(Kind, Kind); 4] = [
    (Kind::LPar, Kind::RPar),
    (Kind::LBrace, Kind::RBrace),
    (Kind::LBracket, Kind::RBracket),
    (Kind::OpenAngle, Kind::CloseAngle),
];

/// The bracket that closes one of kind `opening`.
fn closing_of(opening: Kind) -> Option<Kind> {
    BRACKETS
        .iter()
        .find(|(open, _)| *open == opening)
        .map(|(_, close)| *close)
}

/// The rule `wrapping`.
pub(super) fn check_wrapping(tree: &Tree, report: &mut Report<'_>) {
    let max_line_length = report.config().max_line_length();
    for node in tree.nodes() {
        match node.kind() {
            Kind::Block | Kind::FunctionLiteral => {
                braces::check_block(node, max_line_length, report);
            }
            Kind::LPar | Kind::LBracket => brackets::check(node, report),
            Kind::SuperTypeList => lists::check_super_types(node, report),
            Kind::ValueParameterList | Kind::ValueArgumentList => {
                lists::check_values(node, report);
            }
            Kind::TypeArgumentList | Kind::TypeParameterList => lists::check_types(node, report),
            Kind::Arrow => arrows::check(node, report),
            Kind::ClosingQuote => brackets::check_closing_quote(node, report),
            _ => {}
        }
    }
}

fn report_missing_after(leaf: Psi<'_>, report: &mut Report<'_>) {
    report.report_at(
        leaf.start() + 1,
        format!("Missing newline after \"{}\"", leaf.text()),
    );
}

fn report_missing_before(leaf: Psi<'_>, report: &mut Report<'_>) {
    report.report_at(
        offset_before(leaf),
        format!("Missing newline before \"{}\"", leaf.text()),
    );
}

/// Reports at `node` itself that it belongs on a line of its own.
fn report_missing_before_at(node: Psi<'_>, report: &mut Report<'_>) {
    report.report_at(
        node.start(),
        format!("A newline was expected before '{}'", node.text()),
    );
}
