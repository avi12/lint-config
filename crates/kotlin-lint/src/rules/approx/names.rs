//! The names a rule leaves alone, read from its `allowedNames` setting.

use crate::config::Config;

/// A set of literal names; detekt reads a regular expression, of which only alternations of
/// plain names are understood here.
pub(super) struct AllowedNames(Vec<String>);

impl AllowedNames {
    /// The names of `rule`'s `allowedNames` setting, or those of `default` when it has none.
    pub(super) fn from_config(config: &Config, rule: &str, default: &str) -> Self {
        let found = config.detekt.rule(rule);
        let pattern = found
            .as_ref()
            .map_or(default, |setting| setting.string("allowedNames", default));
        let names = pattern
            .split('|')
            .map(|part| part.trim_matches(|letter| matches!(letter, '(' | ')' | '^' | '$')))
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect();
        Self(names)
    }

    /// Whether `name` is one of the allowed names.
    pub(super) fn contains(&self, name: &str) -> bool {
        self.0.iter().any(|allowed| allowed == name)
    }
}
