//! The preset's `.editorconfig` and `detekt.yml` with the consumer's detekt file laid over them, typed for rules.

mod detekt;
mod editorconfig;
mod glob;
pub mod yaml;

use std::path::Path;
use std::{fs, io};

pub use detekt::{DetektConfig, RuleConfig};
pub use editorconfig::EditorConfig;

/// The documented ktlint line limit used when no `.editorconfig` sets `max_line_length`.
const DEFAULT_MAX_LINE_LENGTH: usize = 120;

/// What rules read: `config.editorconfig` for ktlint's settings, `config.detekt` for detekt's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Config {
    /// The `.editorconfig` properties for Kotlin files.
    pub editorconfig: EditorConfig,
    /// The detekt rule sets and their settings.
    pub detekt: DetektConfig,
}

impl Config {
    /// The preset in `dir` (its `.editorconfig` and `detekt.yml`; either may be missing).
    pub fn from_preset(dir: &Path) -> io::Result<Self> {
        let mut config = Self::default();
        config.add_editorconfig(&dir.join(".editorconfig"))?;
        config.add_detekt(&dir.join("detekt.yml"))?;
        Ok(config)
    }

    /// Lays an `.editorconfig` file over the config; a missing file adds nothing.
    pub fn add_editorconfig(&mut self, path: &Path) -> io::Result<()> {
        if let Some(text) = read_optional(path)? {
            self.editorconfig.merge(EditorConfig::parse(&text));
        }
        Ok(())
    }

    /// Lays a detekt yml over the config; a missing file adds nothing.
    pub fn add_detekt(&mut self, path: &Path) -> io::Result<()> {
        if let Some(text) = read_optional(path)? {
            self.detekt.merge(DetektConfig::parse(&text));
        }
        Ok(())
    }

    /// ktlint's `max_line_length`.
    #[must_use]
    pub fn max_line_length(&self) -> usize {
        self.editorconfig
            .usize("max_line_length", DEFAULT_MAX_LINE_LENGTH)
    }

    /// Whether `rule` (by its id and tool) runs on `path` under this config.
    #[must_use]
    pub fn is_rule_enabled(&self, rule: &dyn crate::rules::Rule, path: &str) -> bool {
        match rule.tool() {
            crate::finding::Tool::Ktlint => self.editorconfig.is_ktlint_rule_enabled(rule.id()),
            // Detekt's type resolution, which the gate runs it with, crashes on a script, so none is held to its rules
            crate::finding::Tool::Detekt => {
                !crate::rules::is_script(path)
                    && self
                        .detekt
                        .is_enabled(rule.id(), path, rule.is_detekt_default_active())
            }
        }
    }
}

fn read_optional(path: &Path) -> io::Result<Option<String>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}
