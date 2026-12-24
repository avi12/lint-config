//! Steps over the tree that several rules take, and the indents they compare with.

use crate::config::Config;

use crate::rules::psi::{Kind, Psi};

const DEFAULT_INDENT_SIZE: usize = 4;

/// The leaves after a leaf, or those in and after a composite: ktlint's `leaves()`.
pub(super) fn leaves_into(node: Psi<'_>) -> impl Iterator<Item = Psi<'_>> {
    node.leaves_from().skip(usize::from(node.is_leaf()))
}

/// The first leaf in or after `node` that is code: ktlint's `nextCodeLeaf`.
pub(super) fn next_code_leaf_into(node: Psi<'_>) -> Option<Psi<'_>> {
    leaves_into(node).find(|leaf| leaf.is_code())
}

/// Whether `node` or a node around it is of `kind`.
pub(super) fn is_part_of(node: Psi<'_>, kind: Kind) -> bool {
    node.kind() == kind || node.ancestors().any(|above| above.kind() == kind)
}

/// Follows the first child of each kind in turn.
pub(super) fn descend<'t>(node: Psi<'t>, path: &[Kind]) -> Option<Psi<'t>> {
    path.iter()
        .try_fold(node, |current, kind| current.child(*kind))
}

/// The offset of the character before `node`.
pub(super) fn offset_before(node: Psi<'_>) -> usize {
    node.prev_leaf()
        .and_then(|leaf| leaf.text().chars().next_back())
        .map_or(node.start(), |letter| node.start() - letter.len_utf8())
}

/// The names between commas in the editorconfig entry `key`.
pub(super) fn listed_names<'c>(config: &'c Config, key: &str) -> impl Iterator<Item = &'c str> {
    config
        .editorconfig
        .get(key)
        .into_iter()
        .flat_map(|names| names.split(','))
        .map(str::trim)
}

/// The limit in the editorconfig entry `key`; `unset` means there is none.
pub(super) fn limit(config: &Config, key: &str, default: usize) -> usize {
    match config.editorconfig.get(key) {
        Some("unset") => usize::MAX,
        _ => config.editorconfig.usize(key, default),
    }
}

/// One step of indentation under `config`.
pub(super) fn indent_step(config: &Config) -> String {
    if config.editorconfig.get("indent_style") == Some("tab") {
        return "\t".to_owned();
    }
    " ".repeat(
        config
            .editorconfig
            .usize("indent_size", DEFAULT_INDENT_SIZE),
    )
}

/// The indent of the line `node` starts on.
pub(super) fn line_indent(node: Psi<'_>) -> &str {
    node.leaves_before()
        .find(|leaf| leaf.is_newline_space())
        .map_or("", |space| last_line(space.text()))
}

/// What comes after the last line break of `text`.
pub(super) fn last_line(text: &str) -> &str {
    text.rsplit('\n').next().unwrap_or_default()
}

/// Whether `leaf` holds exactly `breaks` line breaks and then the indent `parts` make up.
pub(super) fn is_line_break(leaf: Option<Psi<'_>>, breaks: usize, parts: [&str; 2]) -> bool {
    let [indent, step] = parts;
    leaf.map(|leaf| leaf.text().replace("\r\n", "\n"))
        .and_then(|text| {
            text.strip_prefix(&"\n".repeat(breaks))
                .and_then(|rest| rest.strip_prefix(indent))
                .map(|rest| rest == step)
        })
        .unwrap_or(false)
}

/// Whether a raw string goes over several lines.
pub(super) fn is_multiline_template(template: Psi<'_>) -> bool {
    template.kind() == Kind::StringTemplate
        && template.children().any(|entry| is_string_line_break(entry))
}

/// Whether `entry` is a line break in a raw string.
pub(super) fn is_string_line_break(entry: Psi<'_>) -> bool {
    matches!(entry.text(), "\n" | "\r\n")
}

/// Whether one of the `calls`, such as `trimIndent()`, directly follows the string `template`.
pub(super) fn is_followed_by(template: Psi<'_>, calls: &[&str]) -> bool {
    template
        .after()
        .find(|sibling| sibling.kind() != Kind::Dot)
        .filter(|sibling| sibling.kind() == Kind::CallExpression)
        .is_some_and(|call| calls.contains(&call.text()))
}

/// Whether a lambda has a parameter list, which may be empty: `{ -> }`.
pub(super) fn has_parameter_list(literal: Psi<'_>) -> bool {
    let is_literal = literal.kind() == Kind::FunctionLiteral;
    is_literal && literal.child(Kind::Arrow).is_some()
}
