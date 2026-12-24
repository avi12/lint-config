//! `import-ordering` and `no-unused-imports`.

use std::collections::HashSet;

use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(ImportOrdering), Box::new(NoUnusedImports)]
}

/// One `import` line: where it is, its path and its alias.
struct Import<'t> {
    start: usize,
    end: usize,
    path: &'t str,
    alias: Option<&'t str>,
}

impl Import<'_> {
    /// The name the file uses for the import.
    fn name(&self) -> &str {
        self.alias
            .unwrap_or_else(|| self.path.rsplit('.').next().unwrap_or(self.path))
    }

    /// The group of the default layout `*,java.**,javax.**,kotlin.**,^` (aliases last).
    fn group(&self) -> u8 {
        if self.alias.is_some() {
            4
        } else if self.path.starts_with("java.") {
            1
        } else if self.path.starts_with("javax.") {
            2
        } else if self.path.starts_with("kotlin.") {
            3
        } else {
            0
        }
    }
}

fn imports_of(file: &SourceFile) -> Vec<Import<'_>> {
    let root = file.root();
    let mut cursor = root.walk();
    root.children(&mut cursor)
        .filter(|child| child.kind() == "import")
        .map(|node| {
            let text = file.text_of(node).trim();
            let body = text.strip_prefix("import").unwrap_or(text).trim();
            let (path, alias) = match body.split_once(" as ") {
                Some((path, alias)) => (path.trim(), Some(alias.trim())),
                None => (body, None),
            };
            Import {
                start: node.start_byte(),
                end: node.end_byte(),
                path,
                alias,
            }
        })
        .collect()
}

struct ImportOrdering;

impl Rule for ImportOrdering {
    fn id(&self) -> &'static str {
        "import-ordering"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let imports = imports_of(file);
        let Some(first) = imports.first() else {
            return;
        };
        let is_unordered = imports.windows(2).any(|pair| {
            let [left, right] = pair else {
                return false;
            };
            let gap = file.text.get(left.end..right.start).unwrap_or_default();
            let has_blank_line = gap.matches('\n').count() > 1;
            let is_misordered = (left.group(), left.path) > (right.group(), right.path);
            has_blank_line || is_misordered
        });
        if is_unordered {
            report.report_at(
                first.start,
                "Imports must be ordered in lexicographic order without any empty lines in-between with \"java\", \"javax\", \"kotlin\" and aliases in the end",
            );
        }
    }
}

/// Names the language reads without a mention, such as a delegate's `getValue`.
const IMPLICIT: &[&str] = &[
    "getValue",
    "setValue",
    "provideDelegate",
    "invoke",
    "iterator",
    "hasNext",
    "next",
    "compareTo",
    "contains",
    "get",
    "set",
    "plus",
    "minus",
    "times",
    "div",
    "rem",
    "unaryMinus",
    "unaryPlus",
    "not",
    "inc",
    "dec",
    "rangeTo",
    "rangeUntil",
    "equals",
    "plusAssign",
    "minusAssign",
    "timesAssign",
    "divAssign",
    "remAssign",
];

struct NoUnusedImports;

impl Rule for NoUnusedImports {
    fn id(&self) -> &'static str {
        "no-unused-imports"
    }

    fn tool(&self) -> Tool {
        Tool::Ktlint
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let imports = imports_of(file);
        let Some(last) = imports.last() else {
            return;
        };
        let mut used = HashSet::new();
        collect_words(file, last.end, &mut used);
        for import in &imports {
            let name = import.name().trim_matches('`');
            let is_unused = !import.path.ends_with('*')
                && !used.contains(name)
                && !IMPLICIT.contains(&name)
                && !name.starts_with("component");
            if is_unused {
                report.report_at(import.start, "Unused import");
            }
        }
    }
}

/// Adds every identifier after `from` that is code or `KDoc` (other comments do not count).
fn collect_words<'t>(file: &'t SourceFile, from: usize, used: &mut HashSet<&'t str>) {
    let text = file.text.as_str();
    let mut word_start: Option<usize> = None;
    for (index, symbol) in text.char_indices().chain([(text.len(), ' ')]) {
        let is_word = symbol.is_alphanumeric() || symbol == '_';
        match (is_word, word_start) {
            (true, None) => word_start = Some(index),
            (false, Some(begin)) => {
                word_start = None;
                let is_plain_comment = file.is_in_comment(begin) && !is_kdoc(file, begin);
                if begin >= from && !is_plain_comment {
                    used.extend(text.get(begin..index));
                }
            }
            _ => {}
        }
    }
}

/// Whether the comment around `offset` is a `/** */` block.
fn is_kdoc(file: &SourceFile, offset: usize) -> bool {
    let before = file.text.get(..offset).unwrap_or_default();
    let Some(open) = before.rfind("/*") else {
        return false;
    };
    file.text
        .get(open..)
        .is_some_and(|rest| rest.starts_with("/**"))
        && file.is_in_comment(open)
}
