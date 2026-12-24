//! The complexity family of rules; its agent fills in `rules`.

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    Vec::new()
}
