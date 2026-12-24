//! `backing-property-naming`: `_name` is private and backs a public `name` or `getName()`.

use tree_sitter::Node;

use super::family::Kind;
use super::names::{has_modifier, name_node};
use crate::pattern::Pattern;
use crate::rules::Report;
use crate::rules::format::walk::{each_node, is_class_body};
use crate::source::SourceFile;

/// The modifiers that hide a declaration.
const HIDING: [&str; 3] = ["private", "protected", "internal"];

/// Checks every property of `file` whose name starts with an underscore.
pub(super) fn backing_property(file: &SourceFile, report: &mut Report<'_>) {
    let pattern = Pattern::of_any_alphabet("_[a-z][a-zA-Z0-9]*");
    each_node(file.root(), &mut |node| {
        if Kind::from_node(node) != Some(Kind::Property) || has_modifier(file, node, "override") {
            return;
        }
        let Some(name) = name_node(node) else {
            return;
        };
        let text = file.text_of(name);
        let Some(plain) = text.strip_prefix('_').filter(|plain| !plain.is_empty()) else {
            return;
        };
        let complaints = [
            (!pattern.matches_whole(text)).then_some(
                "Backing property should start with underscore followed by lower camel case",
            ),
            (!is_private(file, node))
                .then_some("Backing property not allowed when 'private' modifier is missing"),
            complaint_about_partner(file, node, plain),
        ];
        for complaint in complaints.into_iter().flatten() {
            report.report_at(name.start_byte(), complaint);
        }
    });
}

/// Whether the property, or the companion object it is in, is private.
fn is_private(file: &SourceFile, property: Node<'_>) -> bool {
    let owner = property.parent().and_then(|body| body.parent());
    has_modifier(file, property, "private")
        || owner.is_some_and(|object| {
            object.kind() == "companion_object" && has_modifier(file, object, "private")
        })
}

/// What is wrong with the property or function that `property` backs.
fn complaint_about_partner(
    file: &SourceFile,
    property: Node<'_>,
    plain: &str,
) -> Option<&'static str> {
    let Some(partner) = partner_of(file, property, plain) else {
        return Some(
            "Backing property is only allowed when a matching property or function exists",
        );
    };
    HIDING
        .iter()
        .any(|word| has_modifier(file, partner, word))
        .then_some(
            "Backing property is only allowed when the matching property or function is public",
        )
}

/// The property `plain`, else the function `getPlain()`, of the class around `property`; a companion object may back
/// what the class around it shows.
fn partner_of<'t>(file: &SourceFile, property: Node<'t>, plain: &str) -> Option<Node<'t>> {
    let body = class_body_around(property)?;
    let outer = body
        .parent()
        .filter(|object| object.kind() == "companion_object")
        .and_then(class_body_around);
    let mut symbols = plain.chars();
    let first = symbols.next()?;
    let getter = format!("get{}{}", first.to_uppercase(), symbols.as_str());
    let find = |kind: Kind, name: &str| {
        [Some(body), outer]
            .into_iter()
            .flatten()
            .find_map(|scope| member_of(file, scope, kind, name))
    };
    find(Kind::Property, plain).or_else(|| find(Kind::Function, &getter))
}

fn class_body_around(node: Node<'_>) -> Option<Node<'_>> {
    let mut current = node.parent();
    while let Some(parent) = current.filter(|parent| !is_class_body(*parent)) {
        current = parent.parent();
    }
    current
}

/// The member of `body` of that kind and name; a function counts only without parameters.
fn member_of<'t>(file: &SourceFile, body: Node<'t>, kind: Kind, name: &str) -> Option<Node<'t>> {
    let mut cursor = body.walk();
    body.children(&mut cursor).find(|child| {
        Kind::from_node(*child) == Some(kind)
            && name_node(*child).is_some_and(|found| file.text_of(found) == name)
            && (kind != Kind::Function || !has_parameter(*child))
    })
}

fn has_parameter(function: Node<'_>) -> bool {
    let mut cursor = function.walk();
    function
        .children(&mut cursor)
        .filter(|child| child.kind() == "function_value_parameters")
        .any(|list| {
            let mut inner = list.walk();
            list.children(&mut inner)
                .any(|child| child.kind() == "parameter")
        })
}
