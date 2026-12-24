//! ktlint's `filename` and `package-name`.

use std::path::Path;

use super::tree_rule::{Check, boxed};
use crate::config::Config;
use crate::pattern::Pattern;
use crate::rules::psi::{Kind, Psi, Tree};
use crate::rules::{Report, Rule};

/// The file of package documentation, which keeps its lowercase name.
const PACKAGE_FILE: &str = "package.kt";
const FILE_NAME: &str = "[A-Z][A-Za-z\\d]*";
const PACKAGE: &str = "[a-z_][a-zA-Z\\d_]*(\\.[a-z_][a-zA-Z\\d_]*)*";

/// Every rule of the family by name.
const RULES: [(&str, Check); 2] = [("filename", filename), ("package-name", package_name)];

/// The rules of this family under `config`.
pub(super) fn rules(_config: &Config) -> Vec<Box<dyn Rule>> {
    boxed(&RULES)
}

/// `filename`: a file with one class is named after it, any other file in `PascalCase`.
fn filename(tree: &Tree, report: &mut Report<'_>) {
    let path = report.path();
    let is_source = Path::new(path)
        .extension()
        .is_some_and(|extension| extension == "kt");
    if !is_source || path.ends_with(PACKAGE_FILE) {
        return;
    }
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let stem = name.split('.').next().unwrap_or(name);
    if let Some(message) = complaint(tree, stem) {
        report.report_at(0, message);
    }
}

/// What is wrong with the name `stem` of the file, if anything is.
fn complaint(tree: &Tree, stem: &str) -> Option<String> {
    let top: Vec<Psi<'_>> = tree
        .nodes()
        .next()
        .into_iter()
        .flat_map(Psi::children)
        .filter(|child| !is_private(*child))
        .collect();
    let mut names: Vec<(Kind, &str)> = Vec::new();
    for declaration in &top {
        let name = declaration.child(Kind::Identifier).map(plain_name);
        let found = name.map(|name| (declaration.kind(), name));
        names.extend(found.filter(|found| !names.contains(found)));
    }
    let mut classes = names.iter().filter(|(kind, _)| *kind == Kind::Class);
    if let (Some((_, name)), None) = (classes.next(), classes.next()) {
        if !top.iter().any(|other| is_unrelated(*other, name)) {
            return (stem != *name).then(|| {
                format!("File '{stem}.kt' contains a single class, and possibly related top level declarations for that class. The file should be named after the class, '{name}.kt'")
            });
        }
    } else if let [(Kind::ObjectDeclaration | Kind::TypeAlias, name)] = names.as_slice() {
        let name = pascal_case(name);
        return (stem != name).then(|| {
            format!("File '{stem}.kt' contains a single top level declaration and should be named '{name}.kt'")
        });
    }
    let is_pascal = Pattern::of_any_alphabet(FILE_NAME).matches_whole(stem);
    (!is_pascal).then(|| format!("File name '{stem}.kt' should conform PascalCase"))
}

fn is_private(declaration: Psi<'_>) -> bool {
    declaration
        .child(Kind::ModifierList)
        .is_some_and(|list| list.children().any(|modifier| modifier.text() == "private"))
}

fn plain_name(identifier: Psi<'_>) -> &str {
    let text = identifier.text();
    text.strip_prefix('`')
        .and_then(|rest| rest.strip_suffix('`'))
        .unwrap_or(text)
}

/// Whether `other` has nothing to do with the class `name`, so that the file is about more than the class.
fn is_unrelated(other: Psi<'_>, name: &str) -> bool {
    match other.kind() {
        Kind::ObjectDeclaration | Kind::TypeAlias | Kind::Property => true,
        // the first type is the receiver, or what the function returns when it has none
        Kind::Fun => other
            .child(Kind::TypeReference)
            .is_none_or(|first| !first.text().contains(name)),
        _ => false,
    }
}

fn pascal_case(name: &str) -> String {
    let mut symbols = name.chars();
    symbols
        .next()
        .map_or_default(|first| first.to_uppercase().chain(symbols).collect())
}

/// `package-name`: no underscore, and only letters and digits.
fn package_name(tree: &Tree, report: &mut Report<'_>) {
    let is_name = |kind| {
        matches!(
            kind,
            Kind::DotQualifiedExpression | Kind::ReferenceExpression
        )
    };
    let name = tree
        .all(Kind::PackageDirective)
        .next()
        .and_then(|package| package.children().find(|child| is_name(child.kind())));
    let Some(name) = name else {
        return;
    };
    let message = if name.text().contains('_') {
        "Package name must not contain underscore"
    } else if Pattern::of_any_alphabet(PACKAGE).matches_whole(name.text()) {
        return;
    } else {
        "Package name contains a disallowed character"
    };
    report.report_at(name.start(), message);
}
