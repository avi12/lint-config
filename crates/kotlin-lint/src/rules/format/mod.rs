//! The ktlint formatting rules that need no types: imports, spacing and blank lines.

mod blank_lines;
mod imports;
mod spacing;
mod walk;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    let mut all = imports::rules();
    all.extend(spacing::rules());
    all.extend(blank_lines::rules());
    all
}
