//! `annotation`: a list of annotations of which each needs its own line.

use crate::rules::Report;

use super::super::psi::{Kind, Psi};
use super::annotations::{Loose, is_after_entry_on_line, is_entry};

/// The target of an annotation on the receiver of a function.
const RECEIVER_TARGET: &str = "receiver";

/// What closes a doc comment.
const DOC_END: &str = "*/";

/// Whether the annotations of `list` may not share lines.
pub(super) fn needs_own_lines(list: Psi<'_>, loose: &Loose<'_>) -> bool {
    has_entry_with_arguments(list, loose)
        || has_entries_on_one_line(list)
        || is_on_constructor(list)
}

fn is_of_value(list: Psi<'_>) -> bool {
    list.is_in(Kind::ValueParameter) || list.is_in(Kind::ValueArgument)
}

fn has_entry_with_arguments(list: Psi<'_>, loose: &Loose<'_>) -> bool {
    let is_on_receiver = |entry: Psi<'_>| {
        entry
            .child(Kind::AnnotationTarget)
            .is_some_and(|target| target.text() == RECEIVER_TARGET)
    };
    !is_of_value(list)
        && list
            .children()
            .any(|child| loose.needs_own_line(child) && !is_on_receiver(child))
}

fn has_entries_on_one_line(list: Psi<'_>) -> bool {
    !is_of_value(list)
        && list
            .children()
            .filter(is_entry)
            .last()
            .is_some_and(is_after_entry_on_line)
}

fn is_on_constructor(list: Psi<'_>) -> bool {
    let is_before_constructor = list
        .next_code()
        .is_some_and(|sibling| sibling.kind() == Kind::ConstructorKeyword);
    is_before_constructor && list.child(Kind::AnnotationEntry).is_some()
}

pub(super) fn check_list(list: Psi<'_>, loose: &Loose<'_>, report: &mut Report<'_>) {
    if !needs_own_lines(list, loose) {
        return;
    }
    let entries = list
        .children()
        .filter(is_entry)
        .filter(|entry| loose.needs_own_line(*entry) || !shares_line_with_plain(*entry, loose));
    for (index, entry) in entries.enumerate() {
        let before = entry.prev_leaf().filter(|leaf| !leaf.is_newline_space());
        let Some(before) = before else {
            continue;
        };
        if index > 0 || !is_after_class_parameters(before) {
            report.report_at(leaf_start(before), "Expected newline before annotation");
        }
    }
    let final_entry = list.children().filter(is_entry).last();
    if let Some(space) = final_entry.and_then(leaf_before_next_code) {
        report.report_at(leaf_start(space), "Expected newline after last annotation");
    }
    let is_before_operator = list
        .next_code()
        .is_some_and(|sibling| sibling.kind() == Kind::OperationReference);
    let following = Some(list)
        .filter(|list| list.kind() == Kind::AnnotatedExpression && !is_before_operator)
        .and_then(leaf_before_next_code);
    if let Some(leaf) = following {
        report.report_at(leaf_start(leaf), "Expected newline");
    }
}

/// Where ktlint's own leaf starts: a doc comment ends in one that holds just its last two characters.
fn leaf_start(leaf: Psi<'_>) -> usize {
    if leaf.kind() == Kind::DocComment {
        leaf.end() - DOC_END.len()
    } else {
        leaf.start()
    }
}

/// The leaf before the code that follows `node`, unless that is a line break.
fn leaf_before_next_code(node: Psi<'_>) -> Option<Psi<'_>> {
    node.next_code_leaf()?
        .prev_leaf()
        .filter(|leaf| !leaf.is_newline_space())
}

/// Whether an annotation without arguments comes before `entry` on its line.
fn shares_line_with_plain(entry: Psi<'_>, loose: &Loose<'_>) -> bool {
    entry
        .before()
        .take_while(|sibling| !sibling.is_newline_space() && !loose.needs_own_line(*sibling))
        .any(|sibling| is_entry(&sibling))
}

/// Whether `leaf` stands in `) : @Annotation Type` of a class whose parameters go over lines.
fn is_after_class_parameters(leaf: Psi<'_>) -> bool {
    let colon = leaf
        .prev_code()
        .filter(|before| before.kind() == Kind::Colon && leaf.is_in(Kind::Class));
    colon
        .and_then(Psi::prev_code_leaf)
        .is_some_and(|closing| closing.kind() == Kind::RPar && closing.starts_line())
}
