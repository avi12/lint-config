//! `TooManyFunctions` and `LargeClass`: how much a file, class or object holds.

use std::collections::HashMap;

use tree_sitter::Node;

use super::util::{
    CLASS_LIKE, all_of_kind, annotation_names, child_of_kind, class_body, enclosing_class_like,
    enclosing_function, has_modifier, lines_of_code, name_node, plain, start_with_doc,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const DEFAULT_FUNCTION_THRESHOLD: usize = 11;
const DEFAULT_CLASS_LINES: usize = 600;

/// The folders of test sources, which detekt's default config leaves `TooManyFunctions` out of.
const TEST_FOLDERS: &[&str] = &[
    "test",
    "androidTest",
    "commonTest",
    "jvmTest",
    "androidUnitTest",
    "androidInstrumentedTest",
    "jsTest",
    "iosTest",
];

/// The kinds of declaration `TooManyFunctions` counts in, with the config key of each threshold.
struct Holder {
    label: &'static str,
    plural: &'static str,
    threshold: usize,
}

/// Reports files, classes, interfaces, objects and enums with too many functions.
pub(super) struct TooManyFunctions {
    in_files: usize,
    in_classes: usize,
    in_interfaces: usize,
    in_objects: usize,
    in_enums: usize,
    is_ignoring_deprecated: bool,
    is_ignoring_private: bool,
    is_ignoring_overridden: bool,
    ignored_annotations: Vec<String>,
}

impl TooManyFunctions {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("TooManyFunctions");
        let number = |key, default| {
            rule.as_ref()
                .map_or(default, |rule| rule.usize(key, default))
        };
        let flag = |key| rule.as_ref().is_some_and(|rule| rule.bool(key, false));
        Self {
            in_files: number("thresholdInFiles", DEFAULT_FUNCTION_THRESHOLD),
            in_classes: number("thresholdInClasses", DEFAULT_FUNCTION_THRESHOLD),
            in_interfaces: number("thresholdInInterfaces", DEFAULT_FUNCTION_THRESHOLD),
            in_objects: number("thresholdInObjects", DEFAULT_FUNCTION_THRESHOLD),
            in_enums: number("thresholdInEnums", DEFAULT_FUNCTION_THRESHOLD),
            is_ignoring_deprecated: flag("ignoreDeprecated"),
            is_ignoring_private: flag("ignorePrivate"),
            is_ignoring_overridden: flag("ignoreOverridden"),
            ignored_annotations: rule.map_or_else(Vec::new, |rule| {
                rule.strings("ignoreAnnotatedFunctions")
                    .into_iter()
                    .map(|name| name.trim_start_matches('@').to_owned())
                    .collect()
            }),
        }
    }

    fn count(&self, file: &SourceFile, container: Node<'_>) -> usize {
        let mut cursor = container.walk();
        container
            .children(&mut cursor)
            .filter(|child| child.kind() == "function_declaration")
            .filter(|function| !self.is_ignored(file, *function))
            .count()
    }

    fn is_ignored(&self, file: &SourceFile, function: Node<'_>) -> bool {
        let names = annotation_names(file, function);
        let is_deprecated = self.is_ignoring_deprecated && names.contains(&"Deprecated");
        let is_annotated = names.iter().any(|name| {
            self.ignored_annotations
                .iter()
                .any(|ignored| ignored == name)
        });
        is_deprecated
            || is_annotated
            || (self.is_ignoring_private && has_modifier(function, "private"))
            || (self.is_ignoring_overridden && has_modifier(function, "override"))
    }

    fn holder(&self, declaration: Node<'_>) -> Option<Holder> {
        let holder = match declaration.kind() {
            "class_declaration" => {
                if child_of_kind(declaration, "interface").is_some() {
                    Holder {
                        label: "Interface",
                        plural: "interfaces",
                        threshold: self.in_interfaces,
                    }
                } else if has_modifier(declaration, "enum") {
                    Holder {
                        label: "Enum class",
                        plural: "enum classes",
                        threshold: self.in_enums,
                    }
                } else {
                    Holder {
                        label: "Class",
                        plural: "classes",
                        threshold: self.in_classes,
                    }
                }
            }
            "object_declaration" | "companion_object" | "object_literal" => Holder {
                label: "Object",
                plural: "objects",
                threshold: self.in_objects,
            },
            _ => return None,
        };
        Some(holder)
    }
}

/// Where detekt puts a file's finding: its package line, else its first declaration.
fn package_or_first(root: Node<'_>) -> usize {
    let mut cursor = root.walk();
    let found = root.named_children(&mut cursor).find(|child| {
        !matches!(child.kind(), "file_annotation" | "import" | "shebang")
            && !child.kind().contains("comment")
    });
    found.map_or(0, |child| child.start_byte())
}

impl Rule for TooManyFunctions {
    fn id(&self) -> &'static str {
        "TooManyFunctions"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let has_own_excludes = report
            .config()
            .detekt
            .rule("TooManyFunctions")
            .is_some_and(|rule| rule.get("excludes").is_some());
        let is_in_tests = file
            .path
            .split(['/', '\\'])
            .any(|part| TEST_FOLDERS.contains(&part));
        if is_in_tests && !has_own_excludes {
            return;
        }
        let root = file.root();
        let top_level = self.count(file, root);
        if top_level >= self.in_files {
            report.report_at(
                package_or_first(root),
                format!(
                    "File '{}' with '{top_level}' functions detected. Defined threshold inside \
                     files is set to '{}'",
                    file.path, self.in_files
                ),
            );
        }
        let mut declarations = Vec::new();
        for kind in [
            "class_declaration",
            "object_declaration",
            "companion_object",
            "object_literal",
        ] {
            declarations.extend(all_of_kind(root, kind));
        }
        declarations.sort_by_key(Node::start_byte);
        for declaration in declarations {
            // detekt does not look into function bodies.
            if enclosing_function(declaration).is_some() {
                continue;
            }
            let (Some(holder), Some(body)) = (self.holder(declaration), class_body(declaration))
            else {
                continue;
            };
            let amount = self.count(file, body);
            if amount < holder.threshold {
                continue;
            }
            let (offset, name) = name_node(declaration).map_or_else(
                || (start_with_doc(file, declaration), unnamed(declaration)),
                |name| (name.start_byte(), plain(file.text_of(name))),
            );
            report.report_at(
                offset,
                format!(
                    "{} '{name}' with '{amount}' functions detected. Defined threshold \
                         inside {} is set to '{}'",
                    holder.label, holder.plural, holder.threshold
                ),
            );
        }
    }
}

/// Reports classes, objects and enum entries with at least `threshold` lines of code.
pub(super) struct LargeClass {
    threshold: usize,
}

impl LargeClass {
    pub(super) fn new(config: &Config) -> Self {
        let threshold = config
            .detekt
            .rule("LargeClass")
            .map_or(DEFAULT_CLASS_LINES, |rule| {
                rule.usize("threshold", DEFAULT_CLASS_LINES)
            });
        Self { threshold }
    }
}

impl Rule for LargeClass {
    fn id(&self) -> &'static str {
        "LargeClass"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let mut declarations = Vec::new();
        for kind in CLASS_LIKE {
            declarations.extend(all_of_kind(file.root(), kind));
        }
        declarations.sort_by_key(Node::start_byte);
        let own: Vec<usize> = declarations
            .iter()
            .map(|node| lines_of_code(file, *node) + stray_annotation_lines(file, *node))
            .collect();
        let mut nested: HashMap<usize, usize> = HashMap::new();
        for (declaration, lines) in declarations.iter().zip(&own) {
            if let Some(parent) = enclosing_class_like(*declaration) {
                *nested.entry(parent.id()).or_default() += lines;
            }
        }
        for (declaration, lines) in declarations.iter().zip(&own) {
            let inner = nested.get(&declaration.id()).copied().unwrap_or_default();
            if lines.saturating_sub(inner) < self.threshold {
                continue;
            }
            let (offset, name) = name_node(*declaration)
                .or_else(|| child_of_kind(*declaration, "identifier"))
                .map_or_else(
                    || (start_with_doc(file, *declaration), unnamed(*declaration)),
                    |name| (name.start_byte(), plain(file.text_of(name))),
                );
            report.report_at(
                offset,
                format!("Class {name} is too large. Consider splitting it into smaller pieces."),
            );
        }
    }
}

/// What detekt prints for a declaration with no name: `Companion` for one, `null` for an object literal.
fn unnamed(declaration: Node<'_>) -> &'static str {
    if declaration.kind() == "companion_object" {
        "Companion"
    } else {
        "null"
    }
}

/// The grammar reads `@Service(Service.Level.PROJECT)` above a class as an expression of its own;
/// detekt counts it with the class, so its lines are added here.
fn stray_annotation_lines(file: &SourceFile, declaration: Node<'_>) -> usize {
    let Some(previous) = declaration.prev_sibling() else {
        return 0;
    };
    if previous.kind() != "annotated_expression" {
        return 0;
    }
    let shared =
        usize::from(file.row_of(previous.end_byte()) == file.row_of(declaration.start_byte()));
    lines_of_code(file, previous).saturating_sub(shared)
}
