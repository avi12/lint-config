//! Which lambdas certainly have the implicit `it`: without types, only those of the standard scope functions.

use super::syntax;
use crate::rules::psi::{Kind, Psi, Tree};

/// The standard functions that hand their receiver to a lambda as `it`.
const SCOPE_FUNCTIONS: [&str; 4] = ["let", "also", "takeIf", "takeUnless"];

/// The name of the implicit parameter.
pub(super) const IMPLICIT_PARAMETER: &str = "it";

/// Whether the lambda declares no parameter.
fn is_bare(lambda: Psi<'_>) -> bool {
    lambda.child(Kind::FunctionLiteral).is_some_and(|literal| {
        literal.child(Kind::ValueParameterList).is_none() && literal.child(Kind::Arrow).is_none()
    })
}

/// Whether the lambda certainly has an implicit `it`: a bare lambda given to a scope function.
fn has_implicit_it(tree: &Tree, lambda: Psi<'_>) -> bool {
    let call = lambda
        .ancestors()
        .find(|above| !matches!(above.kind(), Kind::LabeledExpression | Kind::LambdaArgument))
        .filter(|above| above.kind() == Kind::CallExpression);
    let is_scope_function = call.and_then(syntax::callee).is_some_and(|name| {
        SCOPE_FUNCTIONS.contains(&name) && !syntax::declares_function(tree, name)
    });
    is_scope_function && is_bare(lambda)
}

/// Whether the lambda's own statements read `it`, outside any lambda inside it.
fn reads_it(lambda: Psi<'_>) -> bool {
    lambda
        .leaves_from()
        .take_while(|leaf| leaf.end() <= lambda.end())
        .filter(|leaf| leaf.kind() == Kind::Identifier && leaf.text() == IMPLICIT_PARAMETER)
        .any(|leaf| {
            leaf.ancestors()
                .find(|above| above.kind() == Kind::LambdaExpression)
                .is_some_and(|nearest| nearest == lambda)
        })
}

/// Whether `lambda` uses an implicit `it` that hides the one of the lambda right around it.
pub(super) fn hides_outer_it(tree: &Tree, lambda: Psi<'_>) -> bool {
    let outer = lambda
        .ancestors()
        .find(|above| above.kind() == Kind::LambdaExpression);
    outer.is_some_and(|outer| {
        reads_it(lambda) && has_implicit_it(tree, lambda) && has_implicit_it(tree, outer)
    })
}

/// Whether an implicit `it` is in scope around `node`.
pub(super) fn is_inside_it(tree: &Tree, node: Psi<'_>) -> bool {
    node.ancestors()
        .filter(|above| above.kind() == Kind::LambdaExpression)
        .any(|lambda| has_implicit_it(tree, lambda))
}
