//! `backing-property-naming`: `_name` is private and backs a public `name` or `getName()`.

use crate::pattern::Pattern;
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// The modifiers that hide a declaration.
const HIDING: [&str; 3] = ["private", "protected", "internal"];

/// Checks every property of the file whose name starts with an underscore.
pub(super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let pattern = Pattern::of_any_alphabet("_[a-z][a-zA-Z0-9]*");
    for property in tree.all(Kind::Property) {
        let Some(name) = property.child(Kind::Identifier) else {
            continue;
        };
        let plain = name
            .text()
            .strip_prefix('_')
            .filter(|plain| !plain.is_empty() && !has_modifier(property, "override"));
        let Some(plain) = plain else {
            continue;
        };
        let complaints = [
            (!pattern.matches_whole(name.text())).then_some(
                "Backing property should start with underscore followed by lower camel case",
            ),
            (!is_private(property))
                .then_some("Backing property not allowed when 'private' modifier is missing"),
            complaint_about_partner(property, plain),
        ];
        for complaint in complaints.into_iter().flatten() {
            report.report_at(name.start(), complaint);
        }
    }
}

/// Whether the declaration has the modifier `word`.
fn has_modifier(declaration: Psi<'_>, word: &str) -> bool {
    declaration
        .child(Kind::ModifierList)
        .is_some_and(|list| list.children().any(|modifier| modifier.text() == word))
}

/// Whether the property, or the companion object it is in, is private.
fn is_private(property: Psi<'_>) -> bool {
    let companion = property.parent().and_then(companion_of);
    has_modifier(property, "private")
        || companion.is_some_and(|object| has_modifier(object, "private"))
}

/// The companion object whose body is `body`.
fn companion_of(body: Psi<'_>) -> Option<Psi<'_>> {
    body.parent().filter(|object| {
        object.kind() == Kind::ObjectDeclaration && has_modifier(*object, "companion")
    })
}

/// What is wrong with the property or function that `property` backs.
fn complaint_about_partner(property: Psi<'_>, plain: &str) -> Option<&'static str> {
    let Some(partner) = partner_of(property, plain) else {
        return Some(
            "Backing property is only allowed when a matching property or function exists",
        );
    };
    HIDING
        .iter()
        .any(|word| has_modifier(partner, word))
        .then_some(
            "Backing property is only allowed when the matching property or function is public",
        )
}

/// The property `plain`, else the function `getPlain()`, of the class around `property`; a companion object may back
/// what the class around it shows.
fn partner_of<'t>(property: Psi<'t>, plain: &str) -> Option<Psi<'t>> {
    let body = class_body_around(property)?;
    let outer = companion_of(body).and_then(class_body_around);
    let mut symbols = plain.chars();
    let first = symbols.next()?;
    let getter = format!("get{}{}", first.to_uppercase(), symbols.as_str());
    let find = |kind: Kind, name: &str| {
        [Some(body), outer]
            .into_iter()
            .flatten()
            .find_map(|scope| member_of(scope, kind, name))
    };
    find(Kind::Property, plain).or_else(|| find(Kind::Fun, &getter))
}

fn class_body_around(node: Psi<'_>) -> Option<Psi<'_>> {
    node.ancestors()
        .find(|above| above.kind() == Kind::ClassBody)
}

/// The member of `body` of that kind and name; a function counts only without parameters.
fn member_of<'t>(body: Psi<'t>, kind: Kind, name: &str) -> Option<Psi<'t>> {
    body.children().find(|child| {
        child.kind() == kind
            && child
                .child(Kind::Identifier)
                .is_some_and(|found| found.text() == name)
            && !has_parameter(*child)
    })
}

fn has_parameter(member: Psi<'_>) -> bool {
    member
        .child(Kind::ValueParameterList)
        .is_some_and(|list| list.child(Kind::ValueParameter).is_some())
}
