//! `VarCouldBeVal`: a local or private `var` this file never writes to again.

use tree_sitter::Node;

use crate::finding::Tool;
use crate::rules::approx::scan::{child_of_kind, has_modifier, identifier_of, walk, word_offsets};
use crate::rules::psi::{Kind, Psi, tree_of};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const WRITES: [&str; 7] = ["+=", "-=", "*=", "/=", "%=", "++", "--"];
const MEMBER_PARENTS: [&str; 3] = ["class_body", "source_file", "enum_class_body"];

/// Goes by name over the whole file, so a write to another variable of the same name hides a finding.
pub(super) struct VarCouldBeVal;

/// Whether the name standing at `start..end` is written to, or handed out as a reference.
fn is_write(text: &str, start: usize, end: usize) -> bool {
    let before = text.get(..start).unwrap_or_default().trim_end();
    let after = text.get(end..).unwrap_or_default().trim_start();
    let is_assigned = after.starts_with('=') && !after.starts_with("==");
    let is_changed = WRITES.iter().any(|operator| after.starts_with(operator));
    let is_prefixed = ["++", "--", "::"]
        .iter()
        .any(|operator| before.ends_with(operator));
    is_assigned || is_changed || is_prefixed
}

fn is_candidate(file: &SourceFile, node: Node<'_>) -> bool {
    let mut cursor = node.walk();
    let is_var = node
        .children(&mut cursor)
        .any(|child| child.kind() == "var");
    let is_member = node
        .parent()
        .is_some_and(|parent| MEMBER_PARENTS.contains(&parent.kind()));
    // A local takes no modifiers: one that has some is a member of a body the grammar misread
    let is_closed = has_modifier(file, node, "private")
        || (!is_member && child_of_kind(node, "modifiers").is_none());
    let is_special = has_modifier(file, node, "lateinit")
        || has_modifier(file, node, "override")
        || ["property_delegate", "setter", "getter"]
            .iter()
            .any(|kind| child_of_kind(node, kind).is_some());
    is_var && is_closed && !is_special
}

impl Rule for VarCouldBeVal {
    fn id(&self) -> &'static str {
        "VarCouldBeVal"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        walk(file.root(), &mut |node| {
            if node.kind() != "property_declaration" || !is_candidate(file, node) {
                return;
            }
            let Some(name) =
                child_of_kind(node, "variable_declaration").and_then(|found| identifier_of(found))
            else {
                return;
            };
            let text = file.text_of(name);
            let has_accessor_after = node
                .next_named_sibling()
                .is_some_and(|next| matches!(next.kind(), "getter" | "setter"));
            let has_write = word_offsets(file, 0..file.text.len(), text)
                .filter(|start| *start > name.end_byte() || *start < name.start_byte())
                .any(|start| is_write(&file.text, start, start + text.len()));
            if !has_write && !has_accessor_after {
                // detekt starts a declaration at the comments that belong to it
                let start = tree_of(file)
                    .and_then(|tree| {
                        tree.all(Kind::Property)
                            .find(|property| {
                                property
                                    .name()
                                    .is_some_and(|leaf| leaf.start() == name.start_byte())
                            })
                            .map(Psi::start)
                    })
                    .unwrap_or(node.start_byte());
                report.report_at(start, format!("Variable '{text}' could be val."));
            }
        });
    }
}
