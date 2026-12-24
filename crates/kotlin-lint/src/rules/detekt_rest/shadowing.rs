//! `NoNameShadowing`: the compiler's `NAME_SHADOWING` warning, a local name that hides an outer local one.
//! Properties of classes and files are not local, and function parameters are never reported.

use super::{implicit_it, syntax};
use crate::finding::Tool;
use crate::rules::psi::{self, Kind, Psi};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Flags local variables, lambda parameters and loop variables that hide an outer one.
pub(super) struct NoNameShadowing;

/// Whether `node` declares a variable detekt checks: not a function's parameter, not a member.
fn is_checked(node: Psi<'_>) -> bool {
    match node.kind() {
        Kind::Property => node.parent().is_some_and(|parent| {
            matches!(
                parent.kind(),
                Kind::Block | Kind::When | Kind::Then | Kind::Else | Kind::Body
            )
        }),
        Kind::ValueParameter => {
            node.is_in(Kind::For)
                || node
                    .parent()
                    .is_some_and(|list| list.is_in(Kind::FunctionLiteral))
        }
        // The compiler says nothing about the entries of a destructured lambda parameter
        Kind::DestructuringDeclarationEntry => !node
            .parent()
            .and_then(Psi::parent)
            .and_then(Psi::parent)
            .is_some_and(|list| list.is_in(Kind::FunctionLiteral)),
        _ => false,
    }
}

/// Whether `declaration` (a property, parameter or destructuring) introduces `name`.
fn declares(declaration: Psi<'_>, name: &str) -> bool {
    let destructuring = match declaration.kind() {
        Kind::DestructuringDeclaration => Some(declaration),
        Kind::ValueParameter => declaration.child(Kind::DestructuringDeclaration),
        Kind::Property => None,
        _ => return false,
    };
    match destructuring {
        Some(entries) => entries
            .children()
            .any(|entry| syntax::name_of(entry) == Some(name)),
        None => syntax::name_of(declaration) == Some(name),
    }
}

/// Whether any parameter in the list of `holder` introduces `name`.
fn has_parameter(holder: Psi<'_>, name: &str) -> bool {
    holder
        .child(Kind::ValueParameterList)
        .is_some_and(|list| list.children().any(|parameter| declares(parameter, name)))
}

/// Whether a plain primary constructor parameter (no `val`) of the class around `body` is `name`.
fn has_constructor_parameter(body: Psi<'_>, name: &str) -> bool {
    body.parent()
        .and_then(|class| class.child(Kind::PrimaryConstructor))
        .and_then(|constructor| constructor.child(Kind::ValueParameterList))
        .is_some_and(|list| {
            list.children().any(|parameter| {
                declares(parameter, name)
                    && parameter.child(Kind::ValKeyword).is_none()
                    && parameter.child(Kind::VarKeyword).is_none()
            })
        })
}

/// Whether `parent` brings `name` into the scope of its child `node`.
fn introduces(parent: Psi<'_>, node: Psi<'_>, name: &str) -> bool {
    match parent.kind() {
        Kind::Block | Kind::ValueParameterList => {
            node.before().any(|earlier| declares(earlier, name))
        }
        Kind::FunctionLiteral | Kind::Fun | Kind::SecondaryConstructor | Kind::PropertyAccessor => {
            node.kind() != Kind::ValueParameterList && has_parameter(parent, name)
        }
        Kind::Catch => node.kind() == Kind::Block && has_parameter(parent, name),
        Kind::For => {
            node.kind() == Kind::Body
                && parent
                    .child(Kind::ValueParameter)
                    .is_some_and(|variable| declares(variable, name))
        }
        Kind::When => {
            node.kind() == Kind::WhenEntry
                && parent
                    .child(Kind::Property)
                    .is_some_and(|subject| declares(subject, name))
        }
        Kind::ClassBody => {
            matches!(node.kind(), Kind::ClassInitializer | Kind::Property)
                && has_constructor_parameter(parent, name)
        }
        _ => false,
    }
}

/// Whether a local variable called `name` is already in scope where `declaration` stands.
fn is_in_scope(declaration: Psi<'_>, name: &str) -> bool {
    let mut node = declaration;
    while let Some(parent) = node.parent() {
        if introduces(parent, node, name) {
            return true;
        }
        node = parent;
    }
    false
}

impl Rule for NoNameShadowing {
    fn id(&self) -> &'static str {
        "NoNameShadowing"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        // A script's top level is made of statements, not of members
        if psi::is_script(&file.path) {
            return;
        }
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        for node in tree.nodes() {
            if node.kind() == Kind::LambdaExpression {
                if implicit_it::hides_outer_it(&tree, node) {
                    report.report_at(
                        node.start(),
                        "Name shadowed: implicit lambda parameter 'it'",
                    );
                }
                continue;
            }
            if !is_checked(node) {
                continue;
            }
            let Some(identifier) = node.child(Kind::Identifier) else {
                continue;
            };
            let name = syntax::unquoted(identifier.text());
            if name == "_" {
                continue;
            }
            let is_hiding_it =
                name == implicit_it::IMPLICIT_PARAMETER && implicit_it::is_inside_it(&tree, node);
            if is_hiding_it || is_in_scope(node, name) {
                report.report_at(identifier.start(), format!("Name shadowed: {name}"));
            }
        }
    }
}
