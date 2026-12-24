//! Detekt's idiom rules: the shorter or safer way to write what the code says. Where detekt asks
//! the compiler for a type, only a type the file spells out counts; the rest stays quiet.

mod apply;
mod calls;
mod chains;
mod classes;
mod empties;
mod objects;
mod parameters;
mod properties;
mod scopes;
mod syntax;
mod types;
mod useless;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    let mut all: Vec<Box<dyn Rule>> = vec![
        Box::new(apply::UnnecessaryApply),
        Box::new(properties::CanBeNonNullable),
        Box::new(useless::UselessCallOnNotNull),
    ];
    all.extend(calls::rules());
    all.extend(chains::rules());
    all.extend(classes::rules());
    all.extend(empties::rules());
    all.extend(objects::rules());
    all
}
