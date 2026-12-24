//! The ktlint formatting rules, one folder a family.

mod blank;
mod files;
mod indent;
mod inline;
mod naming;
mod signature;
mod spacing;
mod tree_rule;
mod wrap;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of every family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    [
        files::rules(config),
        blank::rules(config),
        indent::rules(config),
        inline::rules(config),
        naming::rules(config),
        signature::rules(config),
        spacing::rules(config),
        wrap::rules(config),
    ]
    .into_iter()
    .flatten()
    .collect()
}
