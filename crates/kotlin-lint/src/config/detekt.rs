//! The detekt config: rule sections, `active`, `excludes` and each rule's own settings.

use super::glob;
use super::yaml::{self, Yaml};

/// A parsed detekt.yml, the preset with the consumer's file laid over it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetektConfig {
    root: Yaml,
}

/// What detekt's own default config gives every run, under the preset and the consumer's file.
const DEFAULTS: &str = include_str!("detekt_defaults.yml");

impl Default for DetektConfig {
    fn default() -> Self {
        Self::parse(DEFAULTS)
    }
}

/// One rule's section of the config: its settings.
#[derive(Clone, Copy, Debug)]
pub struct RuleConfig<'a> {
    node: &'a Yaml,
}

impl DetektConfig {
    /// Reads one yml file's text.
    #[must_use]
    pub fn parse(source: &str) -> Self {
        Self {
            root: yaml::parse(source),
        }
    }

    /// Lays `over` on this config (maps merge, lists replace).
    pub fn merge(&mut self, over: Self) {
        self.root.merge(over.root);
    }

    /// The settings of rule `name` (`MagicNumber`), found in whichever rule set lists it.
    #[must_use]
    pub fn rule(&self, name: &str) -> Option<RuleConfig<'_>> {
        let Yaml::Map(sections) = &self.root else {
            return None;
        };
        sections
            .iter()
            .find_map(|(_, section)| section.get(name))
            .map(|node| RuleConfig { node })
    }

    /// The rule set that lists rule `name`, which a `@Suppress` may name instead of the rule.
    #[must_use]
    pub fn rule_set(&self, name: &str) -> Option<&str> {
        let Yaml::Map(sections) = &self.root else {
            return None;
        };
        sections
            .iter()
            .find(|(_, section)| section.get(name).is_some())
            .map(|(set, _)| set.as_str())
    }

    /// Whether rule `name` runs on `path`: its `active` (else its rule set's, else `default_active`) and not
    /// excluded by the rule's or the rule set's `excludes`.
    #[must_use]
    pub fn is_enabled(&self, name: &str, path: &str, default_active: bool) -> bool {
        let Yaml::Map(sections) = &self.root else {
            return default_active;
        };
        let Some((_, section)) = sections
            .iter()
            .find(|(_, section)| section.get(name).is_some())
        else {
            return default_active;
        };
        let rule = section.get(name);
        let is_active = flag(rule, "active")
            .or_else(|| flag(Some(section), "active"))
            .unwrap_or(default_active);
        is_active && !is_excluded(rule, path) && !is_excluded(Some(section), path)
    }
}

fn flag(node: Option<&Yaml>, key: &str) -> Option<bool> {
    match node?.get(key)?.as_str()? {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

fn is_excluded(node: Option<&Yaml>, path: &str) -> bool {
    node.and_then(|node| node.get("excludes"))
        .and_then(Yaml::as_list)
        .is_some_and(|patterns| {
            patterns
                .iter()
                .filter_map(Yaml::as_str)
                .any(|pattern| glob::matches(pattern, path))
        })
}

impl RuleConfig<'_> {
    /// The raw value of setting `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&Yaml> {
        self.node.get(key)
    }

    /// Setting `key` as text, or `default`.
    #[must_use]
    pub fn string<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.get(key).and_then(Yaml::as_str).unwrap_or(default)
    }

    /// Setting `key` as a number, or `default`.
    #[must_use]
    pub fn usize(&self, key: &str, default: usize) -> usize {
        self.get(key)
            .and_then(Yaml::as_str)
            .and_then(|text| text.parse().ok())
            .unwrap_or(default)
    }

    /// Setting `key` as a boolean, or `default`.
    #[must_use]
    pub fn bool(&self, key: &str, default: bool) -> bool {
        flag(Some(self.node), key).unwrap_or(default)
    }

    /// Setting `key` as a list of scalars (empty when absent).
    #[must_use]
    pub fn strings(&self, key: &str) -> Vec<&str> {
        let items = self.get(key).and_then(Yaml::as_list).unwrap_or_default();
        items.iter().filter_map(Yaml::as_str).collect()
    }

    /// Setting `key` as a list of maps (such as `ForbiddenComment.comments`).
    #[must_use]
    pub fn maps(&self, key: &str) -> &[Yaml] {
        self.get(key).and_then(Yaml::as_list).unwrap_or_default()
    }
}
