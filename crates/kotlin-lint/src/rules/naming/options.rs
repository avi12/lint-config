//! The settings of one rule, read from its detekt section with the detekt defaults behind them.

use crate::config::{Config, RuleConfig};
use crate::finding::Tool;
use crate::pattern::Pattern;

/// A rule's section of the detekt config; every getter falls back to detekt's own default.
pub(super) struct Options<'a> {
    section: Option<RuleConfig<'a>>,
}

impl<'a> Options<'a> {
    pub(super) fn new(config: &'a Config, tool: Tool, id: &str) -> Self {
        let section = match tool {
            Tool::Detekt => config.detekt.rule(id),
            Tool::Ktlint => None,
        };
        Self { section }
    }

    /// Whether the rule's section sets `key`.
    pub(super) fn has(&self, key: &str) -> bool {
        self.section
            .as_ref()
            .is_some_and(|section| section.get(key).is_some())
    }

    /// The text setting `key`.
    pub(super) fn text<'s>(&'s self, key: &str, default: &'s str) -> &'s str {
        self.section
            .as_ref()
            .map_or(default, |section| section.string(key, default))
    }

    /// The number setting `key`.
    pub(super) fn number(&self, key: &str, default: usize) -> usize {
        self.section
            .as_ref()
            .map_or(default, |section| section.usize(key, default))
    }

    /// The true or false setting `key`.
    pub(super) fn flag(&self, key: &str, default: bool) -> bool {
        self.section
            .as_ref()
            .map_or(default, |section| section.bool(key, default))
    }

    /// The text list setting `key`.
    pub(super) fn list(&self, key: &str) -> Vec<&str> {
        self.section
            .as_ref()
            .map_or_else(Vec::new, |section| section.strings(key))
    }

    /// The pattern setting `key`; a pattern this matcher cannot read gives the default.
    pub(super) fn pattern<'s>(&'s self, key: &str, default: &'s str) -> NamedPattern<'s> {
        let source = self.text(key, default);
        let parsed = Pattern::parse(source).or_else(|| Pattern::parse(default));
        NamedPattern { source, parsed }
    }
}

/// A pattern with the text it was written as, which detekt prints in its messages.
pub(super) struct NamedPattern<'a> {
    pub(super) source: &'a str,
    parsed: Option<Pattern>,
}

impl NamedPattern<'_> {
    /// Whether the whole of `name` fits.
    pub(super) fn is_match(&self, name: &str) -> bool {
        self.parsed
            .as_ref()
            .is_none_or(|pattern| pattern.matches_whole(name))
    }
}
