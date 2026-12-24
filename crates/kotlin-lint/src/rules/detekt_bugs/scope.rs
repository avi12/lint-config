//! Which declaration of the file a name stands for, where the file alone can tell.

use super::node::{code, name_of};
use crate::rules::psi::{Kind, Psi};

/// What one scope says about a name.
enum Step<'t> {
    Found(Psi<'t>),
    /// The name is bound, or may be, to something whose type the file does not say.
    Unknown,
    Outwards,
}

/// The property or parameter `name` stands for at `from`.
pub(super) fn resolve<'t>(from: Psi<'t>, name: &str) -> Option<Psi<'t>> {
    // A receiver met on the way out may have a member of the same name, which beats outer scopes
    let mut is_shadowable = false;
    let mut inner = from;
    for scope in from.ancestors() {
        let is_member_scope = matches!(
            scope.kind(),
            Kind::Class | Kind::ObjectDeclaration | Kind::File
        );
        match look(scope, inner, name) {
            Step::Found(found) => {
                return (!(is_member_scope && is_shadowable)).then_some(found);
            }
            Step::Unknown => return None,
            Step::Outwards => {}
        }
        let has_receiver = scope.kind() == Kind::Fun && scope.child(Kind::Dot).is_some();
        let has_parents = is_member_scope
            && (scope.child(Kind::SuperTypeList).is_some()
                || scope
                    .parent()
                    .is_some_and(|above| above.kind() == Kind::ObjectLiteral));
        is_shadowable |= has_receiver || has_parents || scope.kind() == Kind::FunctionLiteral;
        inner = scope;
    }
    None
}

fn look<'t>(scope: Psi<'t>, inner: Psi<'t>, name: &str) -> Step<'t> {
    match scope.kind() {
        Kind::Block => declared_in(inner.before(), name),
        Kind::File | Kind::When => declared_in(code(scope), name),
        Kind::Fun | Kind::SecondaryConstructor => parameter(scope, name),
        Kind::FunctionLiteral => lambda_parameter(scope, name),
        Kind::Class | Kind::ObjectDeclaration => member(scope, inner, name),
        Kind::For | Kind::Catch | Kind::PropertyAccessor => unknown_if_bound(scope, name),
        _ => Step::Outwards,
    }
}

/// The property of this name among `nodes`.
fn declared_in<'t>(nodes: impl Iterator<Item = Psi<'t>>, name: &str) -> Step<'t> {
    for node in nodes {
        match node.kind() {
            Kind::Property if name_of(node) == Some(name) => return Step::Found(node),
            Kind::DestructuringDeclaration if binds(node, name) => return Step::Unknown,
            _ => {}
        }
    }
    Step::Outwards
}

/// Whether a parameter or an entry under `node` has this name.
fn binds(node: Psi<'_>, name: &str) -> bool {
    code(node).any(|child| {
        let is_binder = matches!(
            child.kind(),
            Kind::ValueParameter | Kind::DestructuringDeclarationEntry
        );
        let is_list = matches!(
            child.kind(),
            Kind::ValueParameterList | Kind::DestructuringDeclaration
        );
        (is_binder && name_of(child) == Some(name)) || (is_list && binds(child, name))
    })
}

fn unknown_if_bound<'t>(scope: Psi<'t>, name: &str) -> Step<'t> {
    if binds(scope, name) {
        Step::Unknown
    } else {
        Step::Outwards
    }
}

fn parameters(owner: Psi<'_>) -> impl Iterator<Item = Psi<'_>> {
    owner
        .child(Kind::ValueParameterList)
        .into_iter()
        .flat_map(code)
        .filter(|child| child.kind() == Kind::ValueParameter)
}

fn parameter<'t>(owner: Psi<'t>, name: &str) -> Step<'t> {
    parameters(owner)
        .find(|found| name_of(*found) == Some(name))
        .map_or(Step::Outwards, Step::Found)
}

fn lambda_parameter<'t>(lambda: Psi<'t>, name: &str) -> Step<'t> {
    if let Step::Found(found) = parameter(lambda, name) {
        return Step::Found(found);
    }
    let list = lambda.child(Kind::ValueParameterList);
    let is_implicit = name == "it" && list.is_none();
    if is_implicit || list.is_some_and(|found| binds(found, name)) {
        Step::Unknown
    } else {
        Step::Outwards
    }
}

fn is_property_parameter(parameter: Psi<'_>) -> bool {
    parameter
        .children()
        .any(|child| matches!(child.kind(), Kind::ValKeyword | Kind::VarKeyword))
}

/// A property of the class or its primary constructor; one of its companion is left unread.
fn member<'t>(class: Psi<'t>, inner: Psi<'t>, name: &str) -> Step<'t> {
    let is_initializing = matches!(inner.kind(), Kind::ClassBody | Kind::SuperTypeList);
    if let Some(constructor) = class.child(Kind::PrimaryConstructor)
        && let Step::Found(found) = parameter(constructor, name)
    {
        // A plain constructor parameter is in scope for initializers alone
        return if is_property_parameter(found) {
            Step::Found(found)
        } else if is_initializing {
            Step::Unknown
        } else {
            Step::Outwards
        };
    }
    let Some(body) = class.child(Kind::ClassBody) else {
        return Step::Outwards;
    };
    if let Some(found) = property_of(body, name) {
        return Step::Found(found);
    }
    let is_in_companion = code(body)
        .filter(|child| child.kind() == Kind::ObjectDeclaration)
        .filter_map(|object| object.child(Kind::ClassBody))
        .any(|companion| property_of(companion, name).is_some());
    if is_in_companion {
        Step::Unknown
    } else {
        Step::Outwards
    }
}

/// The property a class body declares under `name`.
fn property_of<'t>(body: Psi<'t>, name: &str) -> Option<Psi<'t>> {
    code(body).find(|child| child.kind() == Kind::Property && name_of(*child) == Some(name))
}

/// The property a class declares under `name`, in its body or its primary constructor.
pub(super) fn member_of<'t>(class: Psi<'t>, name: &str) -> Option<Psi<'t>> {
    let in_constructor = class
        .child(Kind::PrimaryConstructor)
        .and_then(|constructor| {
            parameters(constructor)
                .find(|found| name_of(*found) == Some(name) && is_property_parameter(*found))
        });
    in_constructor.or_else(|| {
        class
            .child(Kind::ClassBody)
            .and_then(|body| property_of(body, name))
    })
}
