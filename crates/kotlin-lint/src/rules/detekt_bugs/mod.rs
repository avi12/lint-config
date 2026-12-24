//! Detekt's potential-bugs and exceptions rules that the lint gate runs with type resolution, done from
//! one file's syntax: each reports only what that syntax proves. See `APPROX.md`.

mod casts;
mod discard;
mod equality;
mod finally;
mod ignored;
mod maps;
mod mutability;
mod names;
mod node;
mod nullness;
mod operators;
mod scope;
mod types;

use crate::config::Config;
use crate::finding::Tool;
use crate::rules::psi::{Tree, tree_of};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// What a rule of this family does with the tree of a file.
trait TreeCheck: Send + Sync {
    /// The name detekt gives the rule.
    const NAME: &'static str;
    /// Looks at `tree` and pushes what it finds to `report`.
    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>);
}

struct Detekt<C>(C);

impl<C: TreeCheck> Rule for Detekt<C> {
    fn id(&self) -> &'static str {
        C::NAME
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if let Some(tree) = tree_of(file) {
            self.0.check_tree(&tree, report);
        }
    }
}

fn boxed(check: impl TreeCheck + 'static) -> Box<dyn Rule> {
    Box::new(Detekt(check))
}

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    vec![
        boxed(equality::AvoidReferentialEquality::new(config)),
        boxed(mutability::DoubleMutabilityForCollection::new(config)),
        boxed(ignored::IgnoredReturnValue::new(config)),
        boxed(maps::MapGetWithNotNullAssertionOperator),
        boxed(nullness::UnnecessaryNotNullOperator),
        boxed(nullness::UnnecessarySafeCall),
        boxed(casts::UnsafeCast),
        boxed(operators::UnusedUnaryOperator),
        boxed(operators::UselessPostfixExpression),
        boxed(finally::ReturnFromFinally::new(config)),
    ]
}
