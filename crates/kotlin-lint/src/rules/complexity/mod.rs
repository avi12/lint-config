//! The complexity family of detekt rules: size, nesting and branching of what the code declares.

mod long_method;
mod params;
mod util;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(long_method::LongMethod::new(config)),
        Box::new(params::LongParameterList::new(config)),
    ]
}
