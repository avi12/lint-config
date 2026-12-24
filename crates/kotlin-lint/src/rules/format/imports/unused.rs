//! `no-unused-imports`.

use std::collections::HashSet;

use tree_sitter::Node;

use super::{Import, bare_text, imports_of};
use crate::finding::Tool;
use crate::rules::format::walk::each_family;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const MESSAGE: &str = "Unused import";

/// Operators the language calls without a mention.
const OPERATORS: [&str; 26] = [
    "unaryPlus",
    "unaryMinus",
    "not",
    "inc",
    "dec",
    "plus",
    "minus",
    "times",
    "div",
    "rem",
    "mod",
    "rangeTo",
    "rangeUntil",
    "contains",
    "get",
    "set",
    "invoke",
    "assign",
    "plusAssign",
    "minusAssign",
    "timesAssign",
    "divAssign",
    "modAssign",
    "equals",
    "compareTo",
    "iterator",
];

/// What a delegate is read and written through; `provideDelegate` counts only in a file that says `by`.
const DELEGATES: [&str; 2] = ["getValue", "setValue"];
const DELEGATE_PROVIDER: &str = "provideDelegate";

/// Nodes whose first `identifier` child is the name they declare, not a use of one.
const DECLARATIONS: [&str; 10] = [
    "class_declaration",
    "object_declaration",
    "companion_object",
    "function_declaration",
    "variable_declaration",
    "parameter",
    "class_parameter",
    "type_parameter",
    "type_alias",
    "enum_entry",
];

/// Nodes of the package line and the imports, where nothing is used.
const PATHS: [&str; 3] = ["import", "package_header", "qualified_identifier"];

/// The `KDoc` tags whose first word names code.
const LINKING_TAGS: [&str; 6] = ["param", "property", "throws", "exception", "see", "sample"];

pub(super) struct NoUnusedImports;

impl Rule for NoUnusedImports {
    fn id(&self) -> &'static str {
        "no-unused-imports"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let imports = imports_of(file);
        if imports.is_empty() {
            return;
        }
        let package = package_of(file);
        let mut used = Uses::default();
        each_family(file.root(), &mut |node, children| {
            used.read(file, node, children);
        });
        if file.root().has_error() {
            let body = imports.last().map_or(0, |last| last.end);
            used.read_words(file.text.get(body..).unwrap_or_default());
        }
        let mut seen = HashSet::new();
        for import in &imports {
            let is_repeated = !seen.insert((import.path.as_str(), import.alias.as_deref()));
            let is_wildcard = import.path.ends_with('*');
            let is_kept =
                is_wildcard || is_from_package(import, &package) || used.has(import.name());
            if is_repeated || !is_kept {
                report.report_at(import.start, MESSAGE);
            }
        }
    }
}

fn package_of(file: &SourceFile) -> String {
    let root = file.root();
    let mut cursor = root.walk();
    root.children(&mut cursor)
        .find(|child| child.kind() == "package_header")
        .map(|header| bare_text(file, header))
        .and_then(|text| text.strip_prefix("package").map(ToOwned::to_owned))
        .unwrap_or_default()
}

/// Whether the import names something of the file's own package, which ktlint leaves to another rule.
fn is_from_package(import: &Import<'_>, package: &str) -> bool {
    // ktlint drops one character after the package even when the file has none
    let rest = if package.is_empty() {
        import.path.get(1..)
    } else {
        import
            .path
            .strip_prefix(package)
            .and_then(|rest| rest.strip_prefix('.'))
    };
    import.alias.is_none() && rest.is_some_and(|rest| !rest.contains('.'))
}

/// The names a file uses.
#[derive(Default)]
struct Uses<'t> {
    names: HashSet<&'t str>,
    has_delegate: bool,
}

impl<'t> Uses<'t> {
    fn read(&mut self, file: &'t SourceFile, node: Node<'t>, children: &[Node<'t>]) {
        let kind = node.kind();
        self.has_delegate |= kind == "by";
        match kind {
            "block_comment" => self.read_links(file.text_of(node)),
            "string_literal" | "multiline_string_literal" => {
                self.read_templates(file.text_of(node));
            }
            _ => {}
        }
        if PATHS.contains(&kind) {
            return;
        }
        let declared = usize::from(DECLARATIONS.contains(&kind));
        let names = children
            .iter()
            .filter(|child| child.kind() == "identifier")
            .skip(declared)
            .map(|name| file.text_of(*name).trim_matches('`'));
        self.names.extend(names);
    }

    /// Every word of `text`: the parser drops names where it loses its way, and an import in use must not look unused.
    fn read_words(&mut self, text: &'t str) {
        let is_break = |symbol: char| !symbol.is_alphanumeric() && symbol != '_';
        self.names.extend(text.split(is_break));
    }

    /// The `$name` templates of a string, which the grammar leaves in its text.
    fn read_templates(&mut self, text: &'t str) {
        for (index, _) in text.match_indices('$') {
            let is_escaped = text.get(..index).is_some_and(|rest| rest.ends_with('\\'));
            if !is_escaped {
                self.names.extend(leading_name(text.get(index + 1..)));
            }
        }
    }

    /// The first and the last name of each `[link]` and of what a tag names.
    fn read_links(&mut self, text: &'t str) {
        if !text.starts_with("/**") {
            return;
        }
        for part in text.split('[').skip(1) {
            if let Some((link, _)) = part.split_once(']') {
                self.add_path(link);
            }
        }
        for part in text.split('@').skip(1) {
            let mut words = part.split_whitespace();
            let is_linking = words.next().is_some_and(|tag| LINKING_TAGS.contains(&tag));
            if let Some(path) = words.next().filter(|_| is_linking) {
                self.add_path(path);
            }
        }
    }

    fn add_path(&mut self, path: &'t str) {
        self.names.extend(path.split('.').next());
        self.names.extend(path.rsplit('.').next());
    }

    fn has(&self, name: &str) -> bool {
        self.names.contains(name)
            || OPERATORS.contains(&name)
            || DELEGATES.contains(&name)
            || (self.has_delegate && name == DELEGATE_PROVIDER)
            || is_component(name)
    }
}

/// Whether `name` is one of the `componentN` operators.
fn is_component(name: &str) -> bool {
    name.strip_prefix("component").is_some_and(|number| {
        !number.is_empty() && number.chars().all(|symbol| symbol.is_ascii_digit())
    })
}

/// The name `text` starts with, if it starts with one.
fn leading_name(text: Option<&str>) -> Option<&str> {
    let text = text?;
    let end = text
        .find(|symbol: char| !symbol.is_alphanumeric() && symbol != '_')
        .unwrap_or(text.len());
    text.get(..end).filter(|name| !name.is_empty())
}
