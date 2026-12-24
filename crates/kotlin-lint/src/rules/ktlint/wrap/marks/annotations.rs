//! `annotation`: which annotations share a line, and with what.

use crate::rules::Report;

use super::super::walk::{descend, listed_names, offset_before};
use super::annotation_lists::{check_list, needs_own_lines};
use crate::rules::psi::{Kind, Psi, Tree};

/// The annotations with arguments that may share a line all the same.
const LOOSE_KEY: &str =
    "ktlint_annotation_handle_annotations_with_parameters_same_as_annotations_without_parameters";

/// The way from an annotation to its name.
const TO_NAME: [Kind; 5] = [
    Kind::ConstructorCallee,
    Kind::TypeReference,
    Kind::UserType,
    Kind::ReferenceExpression,
    Kind::Identifier,
];

/// The annotations with arguments that are treated like those without.
pub(super) struct Loose<'c> {
    names: Vec<&'c str>,
}

impl Loose<'_> {
    /// Whether `node` is an annotation with arguments, which needs a line of its own.
    pub(super) fn needs_own_line(&self, node: Psi<'_>) -> bool {
        let has_arguments =
            node.kind() == Kind::AnnotationEntry && node.child(Kind::ValueArgumentList).is_some();
        let is_loose = || {
            let name = descend(node, &TO_NAME).map(Psi::text);
            self.names
                .iter()
                .any(|loose| *loose == "*" || Some(*loose) == name)
        };
        has_arguments && !is_loose()
    }
}

/// The rule `annotation`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let loose = Loose {
        names: listed_names(report.config(), LOOSE_KEY).collect(),
    };
    for node in tree.nodes() {
        match node.kind() {
            Kind::FileAnnotationList => {
                check_list(node, &loose, report);
                check_blank_line_after(node, report);
            }
            Kind::AnnotatedExpression | Kind::ModifierList => check_list(node, &loose, report),
            Kind::Annotation => check_bracketed(node, report),
            Kind::AnnotationEntry => check_entry(node, report),
            Kind::TypeArgumentList => check_type_arguments(node, &loose, report),
            _ => {}
        }
    }
}

pub(super) fn is_entry(node: &Psi<'_>) -> bool {
    node.kind() == Kind::AnnotationEntry
}

/// Whether another annotation comes before `node` on its line.
pub(super) fn is_after_entry_on_line(node: Psi<'_>) -> bool {
    node.before()
        .take_while(|sibling| !sibling.is_newline_space())
        .any(|sibling| is_entry(&sibling))
}

/// `@[A B]` shares no line with other annotations.
fn check_bracketed(node: Psi<'_>, report: &mut Report<'_>) {
    let is_line_shared = |mut siblings: Box<dyn Iterator<Item = Psi<'_>> + '_>| {
        siblings
            .find(|sibling| is_entry(sibling) || sibling.is_newline_space())
            .is_some_and(|found| is_entry(&found))
    };
    if is_line_shared(Box::new(node.after())) || is_line_shared(Box::new(node.before())) {
        report.report_at(
            node.start(),
            "@[...] style annotations should be on a separate line from other annotations.",
        );
    }
}

fn check_entry(node: Psi<'_>, report: &mut Report<'_>) {
    let first = node
        .parent()
        .and_then(|parent| parent.child(Kind::AnnotationEntry));
    let is_first_on_other_line = node
        .before()
        .take_while(|sibling| Some(*sibling) != first)
        .any(Psi::is_newline_space);
    if is_first_on_other_line && is_after_entry_on_line(node) {
        report.report_at(
            node.start(),
            "All annotations should either be on a single line or all annotations should be on a separate line",
        );
    }
}

fn check_type_arguments(list: Psi<'_>, loose: &Loose<'_>, report: &mut Report<'_>) {
    let projections = || {
        list.children()
            .filter(|child| child.kind() == Kind::TypeProjection)
    };
    let is_annotated = projections()
        .filter_map(|projection| projection.child(Kind::TypeReference))
        .filter_map(|reference| reference.child(Kind::ModifierList))
        .any(|modifiers| needs_own_lines(modifiers, loose));
    if !is_annotated {
        return;
    }
    for projection in projections().filter(|projection| !projection.starts_line()) {
        report.report_at(offset_before(projection), "Expected newline");
    }
    if let Some(closing) = list
        .child(Kind::CloseAngle)
        .filter(|closing| !closing.starts_line())
    {
        report.report_at(closing.start(), "Expected newline");
    }
}

fn check_blank_line_after(list: Psi<'_>, report: &mut Report<'_>) {
    let Some(code) = list.next_code_leaf() else {
        return;
    };
    let is_separated = code
        .leaves_before()
        .find(|leaf| leaf.is_space())
        .is_some_and(|space| matches!(space.text(), "\n\n" | "\r\n\r\n"));
    if !is_separated {
        report.report_at(
            code.start(),
            "File annotations should be separated from file contents with a blank line",
        );
    }
}
