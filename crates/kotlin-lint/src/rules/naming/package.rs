//! The package name rules: detekt's `PackageNaming` and ktlint's `package-name`.

use tree_sitter::Node;

use super::walk::strip_backticks;
use super::{Named, Options, Report, Rule, SourceFile};
use crate::pattern::Pattern;

/// The package names ktlint lets pass.
const PACKAGE: &str = "[a-z_][a-zA-Z\\d_]*(\\.[a-z_][a-zA-Z\\d_]*)*";

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Named::detekt("PackageNaming", true, package_naming),
        Named::ktlint("package-name", package_name),
    ]
}

/// The package directive and the qualified name in it.
fn package_of(file: &SourceFile) -> Option<(Node<'_>, Node<'_>)> {
    let root = file.root();
    let mut cursor = root.walk();
    let header = root
        .children(&mut cursor)
        .find(|child| child.kind() == "package_header")?;
    let mut inner = header.walk();
    let name = header
        .children(&mut inner)
        .find(|child| child.kind() == "qualified_identifier" || child.kind() == "identifier")?;
    Some((header, name))
}

fn package_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let pattern = options.pattern("packagePattern", "[a-z]+(\\.[a-z][A-Za-z0-9]*)*");
    let Some((header, name)) = package_of(file) else {
        return;
    };
    let plain: String = file
        .text_of(name)
        .split('.')
        .map(strip_backticks)
        .collect::<Vec<_>>()
        .join(".");
    if !pattern.is_match(&plain) {
        report.report_at(
            header.start_byte(),
            format!("Package name should match the pattern: {}", pattern.source),
        );
    }
}

fn package_name(file: &SourceFile, report: &mut Report<'_>, _options: &Options<'_>) {
    let Some((_, name)) = package_of(file) else {
        return;
    };
    // whitespace around a dot is as wrong here as a backtick
    let text = file.text_of(name);
    let message = if text.contains('_') {
        "Package name must not contain underscore"
    } else if Pattern::of_any_alphabet(PACKAGE).matches_whole(text) {
        return;
    } else {
        "Package name contains a disallowed character"
    };
    report.report_at(name.start_byte(), message);
}
