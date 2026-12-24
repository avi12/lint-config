//! The ktlint formatting rules that need no types: imports, spacing, lines and blank lines.

mod blank_lines;
mod imports;
pub(in crate::rules) mod layout;
mod lines;
mod semicolons;
mod spacing;
pub(in crate::rules) mod walk;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let mut all = imports::rules();
    all.extend(semicolons::rules());
    all.extend(spacing::rules());
    all.extend(lines::rules(config));
    all.extend(blank_lines::rules());
    all
}
