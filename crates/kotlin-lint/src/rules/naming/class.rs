//! detekt's rules for the names of classes, enum entries and the file's single declaration.

use super::declaration::{Kind, Owner};
use super::walk::declarations;
use super::{CLASS_LIKE, Named, Options, Report, Rule, SourceFile, is_nested_in};

pub(super) fn rules() -> Vec<Box<dyn Rule>> {
    vec![
        Named::detekt("ClassNaming", true, class_naming),
        Named::detekt("EnumNaming", true, enum_naming),
        Named::detekt("ForbiddenClassName", false, forbidden_class_name),
        Named::detekt("MatchingDeclarationName", true, matching_declaration_name),
    ]
}

fn class_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let pattern = options.pattern("classPattern", "[A-Z][a-zA-Z0-9]*");
    for declaration in declarations(file) {
        let is_checked =
            declaration.kind.is_class_like() && !is_nested_in(declaration.node, CLASS_LIKE);
        if !is_checked || pattern.is_match(declaration.text(file)) {
            continue;
        }
        report.report_at(
            declaration.name.start_byte(),
            format!(
                "Class and Object names should match the pattern: {}",
                pattern.source
            ),
        );
    }
}

fn enum_naming(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let pattern = options.pattern("enumEntryPattern", "[A-Z][_a-zA-Z0-9]*");
    for declaration in declarations(file) {
        if declaration.kind != Kind::EnumEntry || pattern.is_match(declaration.text(file)) {
            continue;
        }
        report.report_at(
            declaration.name.start_byte(),
            format!(
                "Enum entry names should match the pattern: {}",
                pattern.source
            ),
        );
    }
}

fn forbidden_class_name(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let forbidden = options.list("forbiddenName");
    if forbidden.is_empty() {
        return;
    }
    for declaration in declarations(file) {
        if !declaration.kind.is_class_like() {
            continue;
        }
        let name = declaration.text(file);
        let lowered = name.to_lowercase();
        let hits: Vec<&str> = forbidden
            .iter()
            .copied()
            .filter(|word| lowered.contains(&word.to_lowercase()))
            .collect();
        if hits.is_empty() {
            continue;
        }
        report.report_at(
            declaration.name.start_byte(),
            format!(
                "Class name {name} is forbidden as it contains: {}",
                hits.join(", ")
            ),
        );
    }
}

fn matching_declaration_name(file: &SourceFile, report: &mut Report<'_>, options: &Options<'_>) {
    let declarations = declarations(file);
    let top_level = || {
        declarations
            .iter()
            .filter(|declaration| declaration.owner == Owner::File && !declaration.is_private())
    };
    let mut classes = top_level().filter(|declaration| declaration.kind.is_class_like());
    let (Some(only), None) = (classes.next(), classes.next()) else {
        return;
    };
    // A class the grammar read as an expression would make another one look alone
    let root = file.root();
    let is_misread = root
        .children(&mut root.walk())
        .any(|child| child.is_error() || child.kind() == "annotated_expression");
    if is_misread {
        return;
    }
    let is_first = declarations
        .iter()
        .find(|declaration| declaration.owner == Owner::File)
        .is_some_and(|declaration| declaration.node.id() == only.node.id());
    let stem = platformless(file_stem(&file.path));
    let is_aliased = top_level()
        .any(|declaration| declaration.kind == Kind::TypeAlias && declaration.plain(file) == stem);
    let name = only.plain(file);
    if stem == name || is_aliased || (options.flag("mustBeFirst", true) && !is_first) {
        return;
    }
    report.report_at(
        only.name.start_byte(),
        format!("The file name '{stem}' does not match the name of the single top-level declaration '{name}'."),
    );
}

/// The multiplatform targets a file name may end in, as in `MyClass.jvm.kt`.
const PLATFORMS: [&str; 9] = [
    "ios", "android", "js", "jvm", "native", "iosArm64", "iosX64", "macosX64", "mingwX64",
];

fn platformless(stem: &str) -> &str {
    stem.rsplit_once('.')
        .filter(|(_, target)| PLATFORMS.contains(target))
        .map_or(stem, |(name, _)| name)
}

/// The file's name without its folder and its `.kt` or `.kts` suffix.
pub(super) fn file_stem(path: &str) -> &str {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    name.strip_suffix(".kts")
        .or_else(|| name.strip_suffix(".kt"))
        .unwrap_or(name)
}
