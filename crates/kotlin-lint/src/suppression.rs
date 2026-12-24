//! What `@Suppress` hides: the code it stands on, and the rules it names, as ktlint and as detekt read them.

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

/// The other names detekt takes for a rule.
const DETEKT_ALIASES: [(&str, &[&str]); 17] = [
    // The compiler's own name: it stops the diagnostic detekt reads
    ("NoNameShadowing", &["NAME_SHADOWING"]),
    ("CyclomaticComplexMethod", &["ComplexMethod"]),
    ("DoubleMutabilityForCollection", &["DoubleMutability"]),
    ("UnsafeCast", &["UNCHECKED_CAST"]),
    ("ClassNaming", &["ClassName"]),
    ("FunctionMaxLength", &["FunctionMaxNameLength"]),
    ("FunctionMinLength", &["FunctionMinNameLength"]),
    ("FunctionNaming", &["FunctionName"]),
    ("InvalidPackageDeclaration", &["PackageDirectoryMismatch"]),
    (
        "PackageNaming",
        &["PackageName", "PackageDirectoryMismatch"],
    ),
    ("MayBeConst", &["MayBeConstant"]),
    (
        "UnusedParameter",
        &[
            "UNUSED_VARIABLE",
            "UNUSED_PARAMETER",
            "unused",
            "UnusedPrivateMember",
        ],
    ),
    ("UnusedPrivateClass", &["unused"]),
    (
        "UnusedPrivateMember",
        &["UNUSED_VARIABLE", "UNUSED_PARAMETER", "unused"],
    ),
    (
        "UnusedPrivateProperty",
        &[
            "UNUSED_VARIABLE",
            "UNUSED_PARAMETER",
            "unused",
            "UnusedPrivateMember",
        ],
    ),
    ("VarCouldBeVal", &["CanBeVal"]),
    ("Deprecation", &["DEPRECATION"]),
];

/// What the arguments of one annotation hide from detekt on the code at `range`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DetektSuppression {
    range: Range<usize>,
    names: Vec<String>,
}

impl DetektSuppression {
    /// The suppression the `names` of an annotation on the code at `range` make, without detekt's own prefix.
    pub(crate) fn new<'n>(range: Range<usize>, names: impl Iterator<Item = &'n str>) -> Self {
        let names = names
            .map(|name| {
                let (prefix, rest) = name.split_at_checked("detekt.".len()).unwrap_or(("", name));
                let is_prefixed = prefix.eq_ignore_ascii_case("detekt.")
                    || prefix.eq_ignore_ascii_case("detekt:");
                if is_prefixed { rest } else { name }.to_owned()
            })
            .collect();
        Self { range, names }
    }

    /// Whether a finding of the detekt rule `id`, of the rule set `set`, at the byte `offset` is hidden.
    pub(crate) fn hides(&self, id: &str, set: Option<&str>, offset: usize) -> bool {
        let aliases = DETEKT_ALIASES
            .iter()
            .find(|(rule, _)| *rule == id)
            .map_or(&[][..], |(_, aliases)| aliases);
        let is_named = |name: &str| {
            let of_set = set.is_some_and(|set| {
                name == set
                    || name
                        .strip_prefix(set)
                        .and_then(|rest| rest.strip_prefix(['.', ':']))
                        == Some(id)
            });
            of_set || name == id || matches!(name, "all" | "All" | "ALL") || aliases.contains(&name)
        };
        self.range.contains(&offset) && self.names.iter().any(|name| is_named(name))
    }
}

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
