//! The rules about imports: `import-ordering`, `no-unused-imports` and `no-wildcard-imports`.

mod ordering;
mod unused;

use tree_sitter::Node;

use super::layout::is_space;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(ordering::ImportOrdering),
        Box::new(unused::NoUnusedImports),
        Box::new(NoWildcardImports),
    ]
}

/// One `import` directive.
struct Import<'t> {
    start: usize,
    end: usize,
    text: &'t str,
    /// The imported path without whitespace and backticks.
    path: String,
    alias: Option<String>,
}

impl Import<'_> {
    /// The name the file uses for the import.
    fn name(&self) -> &str {
        self.alias
            .as_deref()
            .unwrap_or_else(|| self.path.rsplit('.').next().unwrap_or(&self.path))
    }
}

/// The code of `node` and nothing else: comments, whitespace and backticks are left out.
fn bare_text(file: &SourceFile, node: Node<'_>) -> String {
    let mut found = String::new();
    super::walk::each_family(node, &mut |leaf, children| {
        if children.is_empty() && !leaf.kind().contains("comment") {
            found.extend(
                file.text_of(leaf)
                    .chars()
                    .filter(|symbol| !is_space(*symbol) && *symbol != '`'),
            );
        }
    });
    found
}

fn import_of<'t>(file: &'t SourceFile, node: Node<'t>) -> Import<'t> {
    let mut path = String::new();
    let mut alias: Option<String> = None;
    let mut end = node.start_byte();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        let kind = child.kind();
        if kind.contains("comment") || kind == ";" {
            continue;
        }
        end = child.end_byte();
        match kind {
            "import" => {}
            "as" => alias = Some(String::new()),
            _ => alias
                .as_mut()
                .unwrap_or(&mut path)
                .push_str(&bare_text(file, child)),
        }
    }
    Import {
        start: node.start_byte(),
        end,
        text: file.text.get(node.start_byte()..end).unwrap_or_default(),
        path,
        alias,
    }
}

fn imports_of(file: &SourceFile) -> Vec<Import<'_>> {
    let root = file.root();
    let mut cursor = root.walk();
    root.children(&mut cursor)
        .filter(|child| child.kind() == "import")
        .map(|node| import_of(file, node))
        .collect()
}

struct NoWildcardImports;

impl Rule for NoWildcardImports {
    fn id(&self) -> &'static str {
        "no-wildcard-imports"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        for import in imports_of(file) {
            if import.path.ends_with(".*") {
                report.report_at(import.start, "Wildcard import");
            }
        }
    }
}
