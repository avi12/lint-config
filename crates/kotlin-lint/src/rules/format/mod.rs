//! The ktlint formatting rules that need no types: imports, trailing spaces and the final newline.

mod imports;
pub(in crate::rules) mod layout;
mod lines;
pub(in crate::rules) mod walk;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    let mut all = imports::rules();
    all.extend(lines::rules());
    all
}
