//! ktlint's `filename`: a file with one class is named after it, any other file in `PascalCase`.

use std::path::Path;

use super::class::file_stem;
use super::pattern::Pattern;
use super::walk::{Declaration, Kind, Owner, declarations};
use super::{Named, Options, Report, Rule, SourceFile};

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![Named::ktlint("filename", filename)]
}

/// The file's name with its suffix.
fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// Whether `function` is an extension of a type that mentions `class_name`.
fn is_extension_of(file: &SourceFile, function: &Declaration<'_>, class_name: &str) -> bool {
    let mut cursor = function.node.walk();
    function
        .node
        .children(&mut cursor)
        .take_while(|child| child.id() != function.name.id())
        .filter(|child| child.kind().ends_with("type"))
        .any(|receiver| {
            file.text_of(receiver)
                .split(|chr: char| !chr.is_alphanumeric() && chr != '_')
                .any(|segment| segment == class_name)
        })
}

fn filename(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    if Path::new(&file.path)
        .extension()
        .is_none_or(|extension| extension != "kt")
    {
        return;
    }
    let name = file_name(&file.path);
    let all = declarations(file);
    let top: Vec<&Declaration<'_>> = all
        .iter()
        .filter(|declaration| declaration.owner == Owner::File && !declaration.is_private())
        .collect();
    let classes: Vec<&Declaration<'_>> = top
        .iter()
        .copied()
        .filter(|declaration| declaration.kind.is_class_like() && declaration.kind != Kind::Object)
        .collect();
    if let [only] = top.as_slice()
        && matches!(only.kind, Kind::Object | Kind::TypeAlias)
    {
        let expected = only.plain(file);
        if file_stem(&file.path) != expected {
            report.report_at(
                0,
                format!("File '{name}' contains a single top level declaration and should be named '{expected}.kt'"),
            );
        }
        return;
    }
    if let [single] = classes.as_slice() {
        let class_name = single.plain(file);
        let is_related = top.iter().all(|other| {
            other.node.id() == single.node.id()
                || (other.kind == Kind::Function && is_extension_of(file, other, class_name))
        });
        if is_related {
            if file_stem(&file.path) != class_name {
                report.report_at(
                    0,
                    format!(
                        "File '{name}' contains a single class, and possibly related top level declarations for that class. The file should be named after the class, '{class_name}.kt'"
                    ),
                );
            }
            return;
        }
    }
    let is_pascal = Pattern::parse("[A-Z][A-Za-z0-9]*")
        .is_none_or(|pattern| pattern.is_full_match(file_stem(&file.path)));
    if !is_pascal {
        report.report_at(0, format!("File name '{name}' should conform PascalCase"));
    }
}
