//! `enum-entry-name-case` and `no-empty-file`, with the name and modifier helpers of the naming rules here.

use tree_sitter::Node;

use super::family::{Family, Kind, is_comment};
use crate::pattern::Pattern;
use crate::rules::Report;
use crate::rules::format::walk::each_family;
use crate::source::SourceFile;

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
pub(super) fn enum_entry_case(file: &SourceFile, report: &mut Report<'_>) {
    let wanted = report.config().editorconfig.get(CASING_SETTING);
    let [default, ..] = CASINGS;
    let (_, source, message) = CASINGS
        .into_iter()
        .find(|(name, ..)| Some(*name) == wanted)
        .unwrap_or(default);
    let pattern = Pattern::of_any_alphabet(source);
    each_family(file.root(), &mut |parent, children| {
        let family = Family {
            file,
            parent,
            children,
        };
        for (index, child) in children.iter().enumerate() {
            let is_wrong = child.kind() == "enum_entry"
                && name_node(*child).is_some_and(|name| {
                    !pattern.matches_whole(file.text_of(name).trim_matches('`'))
                });
            if is_wrong {
                report.report_at(family.bound_start(index, Kind::EnumEntry), message);
            }
        }
    });
}

/// The name a declaration gives.
pub(super) fn name_node(declaration: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = declaration.walk();
    declaration
        .children(&mut cursor)
        .find_map(|child| match child.kind() {
            "identifier" => Some(child),
            // a property wraps its name together with its type
            "variable_declaration" => name_node(child),
            _ => None,
        })
}

/// Whether the declaration has the modifier `word`.
pub(super) fn has_modifier(file: &SourceFile, declaration: Node<'_>, word: &str) -> bool {
    let mut cursor = declaration.walk();
    let Some(modifiers) = declaration
        .children(&mut cursor)
        .find(|child| child.kind() == "modifiers")
    else {
        return false;
    };
    let mut inner = modifiers.walk();
    modifiers
        .children(&mut inner)
        .any(|child| file.text_of(child) == word)
}

/// `no-empty-file`: nothing but a package, imports and comments.
pub(super) fn empty_file(file: &SourceFile, report: &mut Report<'_>) {
    let root = file.root();
    let mut cursor = root.walk();
    let is_empty = root
        .children(&mut cursor)
        .all(|child| is_comment(child) || matches!(child.kind(), "package_header" | "import"));
    if is_empty {
        let name = file.path.rsplit(['/', '\\']).next().unwrap_or(&file.path);
        report.report_at(0, format!("File '{name}' should not be empty"));
    }
}
