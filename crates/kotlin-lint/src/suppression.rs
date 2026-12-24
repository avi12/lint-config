//! What `@Suppress` hides from ktlint: the code it stands on, and the rules it names.

use std::ops::Range;

/// The prefix of a suppression that names a ktlint rule.
const RULE_PREFIX: &str = "ktlint:";
/// The rule set of every rule here; ktlint also takes a name without it.
const STANDARD_PREFIX: &str = "standard:";
/// The suppression of every ktlint rule.
const EVERY_RULE: &str = "ktlint";

/// The rules ktlint takes a suppression of the IDE to cover as well.
const IDE_NAMES: [(&str, &[&str]); 10] = [
    ("EnumEntryName", &["enum-entry-name-case"]),
    ("RemoveCurlyBracesFromTemplate", &["string-template"]),
    ("ClassName", &["class-naming"]),
    ("FunctionName", &["function-naming"]),
    ("LocalVariableName", &["backing-property-naming"]),
    ("PackageName", &["package-name"]),
    (
        "PropertyName",
        &["property-naming", "backing-property-naming"],
    ),
    ("ConstPropertyName", &["property-naming"]),
    (
        "ObjectPropertyName",
        &["property-naming", "backing-property-naming"],
    ),
    ("PrivatePropertyName", &["property-naming"]),
];

/// The rules no suppression reaches: code that is suppressed still uses its imports.
const UNSUPPRESSED: [&str; 1] = ["no-unused-imports"];

/// The code one annotation stands on, and what it suppresses there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Suppression {
    range: Range<usize>,
    /// The hidden rules; `None` hides all of them.
    rules: Option<Vec<String>>,
}

impl Suppression {
    /// What the `names` in an annotation on the code at `range` hide; `None` when they name no ktlint rule.
    pub(crate) fn new<'n>(
        range: Range<usize>,
        names: impl Iterator<Item = &'n str>,
    ) -> Option<Self> {
        let mut rules = Vec::new();
        for name in names {
            if name == EVERY_RULE {
                return Some(Self { range, rules: None });
            }
            if let Some(rule) = name.strip_prefix(RULE_PREFIX) {
                let rule = rule.strip_prefix(STANDARD_PREFIX).unwrap_or(rule);
                rules.push(rule.to_owned());
                continue;
            }
            let covered = IDE_NAMES.iter().find(|(ide_name, _)| *ide_name == name);
            rules.extend(
                covered
                    .into_iter()
                    .flat_map(|(_, ids)| ids.iter())
                    .map(|id| (*id).to_owned()),
            );
        }
        (!rules.is_empty()).then_some(Self {
            range,
            rules: Some(rules),
        })
    }

    /// Whether a finding of the ktlint rule `id` at the byte `offset` is hidden.
    pub(crate) fn hides(&self, id: &str, offset: usize) -> bool {
        let is_named = self
            .rules
            .as_ref()
            .is_none_or(|rules| rules.iter().any(|rule| rule == id));
        is_named && self.range.contains(&offset) && !UNSUPPRESSED.contains(&id)
    }
}
