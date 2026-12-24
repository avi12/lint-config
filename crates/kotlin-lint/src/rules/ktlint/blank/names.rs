//! `enum-entry-name-case` and `no-empty-file`.

use crate::pattern::Pattern;
use crate::rules::Report;
use crate::rules::format::layout::is_blank;
use crate::rules::psi::{Kind, Psi, Tree, is_script};

/// The setting that picks one of the `CASINGS`.
const CASING_SETTING: &str = "ktlint_enum_entry_name_casing";

/// The casings of enum entries by their value in `.editorconfig` (the default first), each with its pattern and what
/// ktlint says when a name does not fit it.
const CASINGS: [(&str, &str, &str); 3] = [
    (
        "upper_or_camel_cases",
        "[A-Z]([A-Za-z\\d]*|[A-Z_\\d]*)",
        "Enum entry name should be uppercase underscore-separated names like \"ENUM_ENTRY\" or upper camel-case like \"EnumEntry\"",
    ),
    (
        "upper_cases",
        "[A-Z][A-Z_\\d]*",
        "Enum entry name should be uppercase underscore-separated names like \"ENUM_ENTRY\"",
    ),
    (
        "camel_cases",
        "[A-Z]([A-Za-z\\d]*)",
        "Enum entry name should be upper camel-case like \"EnumEntry\"",
    ),
];

/// `enum-entry-name-case`.
pub(super) fn enum_entry_case(tree: &Tree, report: &mut Report<'_>) {
    let wanted = report.config().editorconfig.get(CASING_SETTING);
    let [default, ..] = CASINGS;
    let (_, source, message) = CASINGS
        .into_iter()
        .find(|(name, ..)| Some(*name) == wanted)
        .unwrap_or(default);
    let pattern = Pattern::of_any_alphabet(source);
    for entry in tree.all(Kind::EnumEntry) {
        let is_wrong = entry
            .child(Kind::Identifier)
            .is_some_and(|name| !pattern.matches_whole(name.text().trim_matches('`')));
        if is_wrong {
            report.report_at(entry.start(), message);
        }
    }
}

/// `no-empty-file`: nothing but a package, imports and comments. A script holds the comments after its imports, so one
/// with such a comment is not empty.
pub(super) fn empty_file(tree: &Tree, report: &mut Report<'_>) {
    let children = || {
        let file = tree.nodes().next();
        file.into_iter()
            .flat_map(Psi::children)
            .filter(|child| child.is_code() || child.kind().is_comment())
    };
    let has_code = children().any(|child| {
        let is_trivia = child.kind().is_comment() || is_heading(child.kind());
        !is_trivia && !is_blank(child.text())
    });
    let has_last_comment = children()
        .last()
        .is_some_and(|child| child.kind().is_comment());
    if has_code || (is_script(report.path()) && has_last_comment) {
        return;
    }
    let path = report.path();
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    report.report_at(0, format!("File '{name}' should not be empty"));
}

const fn is_heading(kind: Kind) -> bool {
    matches!(kind, Kind::PackageDirective | Kind::ImportList)
}
