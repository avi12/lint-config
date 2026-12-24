//! ktlint rules about blank lines, comments and naming leftovers.

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    Vec::new()
}
