//! The ktlint formatting rules, one folder a family.

mod blank;
mod indent;
mod inline;
mod signature;
mod tree_rule;
mod wrap;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of every family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    [
        blank::rules(config),
        indent::rules(config),
        inline::rules(config),
        signature::rules(config),
        wrap::rules(config),
    ]
    .into_iter()
    .flatten()
    .collect()
}
