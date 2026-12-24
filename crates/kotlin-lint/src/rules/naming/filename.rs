//! ktlint's `filename`: a file with one class is named after it, any other file in `PascalCase`.

use std::path::Path;

use tree_sitter::Node;

use super::walk::{Declaration, Kind, Owner, declarations};
use super::{Named, Options, Report, Rule, SourceFile};
use crate::pattern::Pattern;

/// The file of package documentation, which keeps its lowercase name.
const PACKAGE_FILE: &str = "package.kt";

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![Named::ktlint("filename", filename)]
}

/// The first type in the header of a function: its receiver, or what it returns when it has none.
fn first_type<'t>(function: &Declaration<'t>) -> Option<Node<'t>> {
    let mut cursor = function.node.walk();
    function
        .node
        .children(&mut cursor)
        .find(|child| child.kind().ends_with("_type"))
}

/// Whether `other` has nothing to do with the class `name`, so that the file is about more than the class.
fn is_unrelated(file: &SourceFile, other: &Declaration<'_>, name: &str) -> bool {
    match other.kind {
        Kind::Object | Kind::TypeAlias | Kind::Property => true,
        Kind::Function => first_type(other).is_none_or(|node| !file.text_of(node).contains(name)),
        _ => false,
    }
}

fn pascal_case(name: &str) -> String {
    let mut symbols = name.chars();
    symbols
        .next()
        .map_or_default(|first| first.to_uppercase().chain(symbols).collect())
}

/// What is wrong with the name `stem` of the file, if anything is.
fn complaint(file: &SourceFile, stem: &str) -> Option<String> {
    let all = declarations(file);
    let top: Vec<&Declaration<'_>> = all
        .iter()
        .filter(|declaration| declaration.owner == Owner::File && !declaration.is_private())
        .collect();
    let mut classes = top
        .iter()
        .filter(|declaration| declaration.kind.is_class_like() && declaration.kind != Kind::Object);
    if let (Some(class), None) = (classes.next(), classes.next()) {
        let name = class.plain(file);
        if !top.iter().any(|other| is_unrelated(file, other, name)) {
            return (stem != name).then(|| {
                format!("File '{stem}.kt' contains a single class, and possibly related top level declarations for that class. The file should be named after the class, '{name}.kt'")
            });
        }
    } else if let [only] = top.as_slice()
        && matches!(only.kind, Kind::Object | Kind::TypeAlias)
    {
        let name = pascal_case(only.plain(file));
        return (stem != name).then(|| {
            format!("File '{stem}.kt' contains a single top level declaration and should be named '{name}.kt'")
        });
    }
    let is_pascal = Pattern::of_any_alphabet("[A-Z][A-Za-z\\d]*").matches_whole(stem);
    (!is_pascal).then(|| format!("File name '{stem}.kt' should conform PascalCase"))
}

fn filename(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    let is_kotlin = Path::new(&file.path)
        .extension()
        .is_some_and(|extension| extension == "kt");
    if !is_kotlin || file.path.ends_with(PACKAGE_FILE) {
        return;
    }
    let name = file.path.rsplit(['/', '\\']).next().unwrap_or(&file.path);
    let stem = name.split('.').next().unwrap_or(name);
    if let Some(message) = complaint(file, stem) {
        report.report_at(0, message);
    }
}
