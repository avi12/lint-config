//! The `.editorconfig` properties that apply to Kotlin files.

use std::collections::HashMap;

/// Properties of the `[*]`, `[*.kt]` and `[*.{kt,kts}]` sections, later ones over earlier ones; keys lowercase.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EditorConfig {
    properties: HashMap<String, String>,
}

impl EditorConfig {
    /// Reads `source`; sections for other file types are skipped.
    #[must_use]
    pub fn parse(source: &str) -> Self {
        let mut properties = HashMap::new();
        let mut is_kotlin = true;
        for line in source.lines().map(str::trim) {
            if line.starts_with(['#', ';']) || line.is_empty() {
                continue;
            }
            if let Some(header) = line
                .strip_prefix('[')
                .and_then(|rest| rest.strip_suffix(']'))
            {
                is_kotlin = header == "*" || header.contains("kt");
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if is_kotlin {
                properties.insert(key.trim().to_lowercase(), value.trim().to_lowercase());
            }
        }
        Self { properties }
    }

    /// Lays `over` on this: its properties win.
    pub fn merge(&mut self, over: Self) {
        self.properties.extend(over.properties);
    }

    /// The raw (lowercase) value of `key`.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(String::as_str)
    }

    /// `key` as a number, or `default` when absent or not a number.
    #[must_use]
    pub fn usize(&self, key: &str, default: usize) -> usize {
        self.get(key)
            .and_then(|value| value.parse().ok())
            .unwrap_or(default)
    }

    /// Whether ktlint's standard rule `id` (`no-wildcard-imports`) runs: on unless set to `disabled`.
    #[must_use]
    pub fn is_ktlint_rule_enabled(&self, id: &str) -> bool {
        self.get(&format!("ktlint_standard_{id}")) != Some("disabled")
    }
}
