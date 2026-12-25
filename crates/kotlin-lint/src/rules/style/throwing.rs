//! The exceptions rules that read a `throw`.

use tree_sitter::Node;

use super::shared::{
    ancestor_of_kind, child_of_kind, code_children, each_node, has_modifier, is_test_path,
    name_node,
};
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The call a `throw` makes (`throw Name(args)`), with the name as written.
struct Thrown<'file, 'tree> {
    throw: Node<'tree>,
    call: Node<'tree>,
    callee: &'file str,
}

impl<'file, 'tree> Thrown<'file, 'tree> {
    fn parse(file: &'file SourceFile, node: Node<'tree>) -> Option<Self> {
        if node.kind() != "throw_expression" {
            return None;
        }
        let call = code_children(node)
            .into_iter()
            .find_map(|child| match child.kind() {
                "call_expression" => Some(child),
                // `throw cause ?: Name(args)`
                "binary_expression" => child
                    .child_by_field_name("right")
                    .filter(|right| right.kind() == "call_expression"),
                _ => None,
            })?;
        let callee = file.text_of(call.child(0)?);
        Some(Self {
            throw: node,
            call,
            callee,
        })
    }

    /// The arguments of the call.
    fn arguments(&self) -> Vec<Node<'tree>> {
        child_of_kind(self.call, "value_arguments").map_or_else(Vec::new, |list| {
            code_children(list)
                .into_iter()
                .filter(|child| child.kind() == "value_argument")
                .collect()
        })
    }

    /// Whether the call has no arguments, or one string (`message = "..."` too).
    fn has_only_a_message(&self) -> bool {
        let arguments = self.arguments();
        match arguments.as_slice() {
            [] => true,
            [only] => code_children(*only)
                .last()
                .is_some_and(|value| value.kind() == "string_literal"),
            _ => false,
        }
    }
}

/// The `kotlin.` and `java.lang.` spellings of a class that is in both.
fn is_named(callee: &str, simple: &str) -> bool {
    callee == simple
        || callee.strip_prefix("kotlin.") == Some(simple)
        || callee.strip_prefix("java.lang.") == Some(simple)
}

/// A rule over each `throw` that makes a call.
pub(super) struct ThrowRule {
    id: &'static str,
    is_test_excluded: bool,
    names: Vec<String>,
    report_throw: fn(&ThrowRule, &SourceFile, &Thrown<'_, '_>, &mut Report<'_>),
}

fn too_generic(rule: &ThrowRule, _: &SourceFile, thrown: &Thrown<'_, '_>, report: &mut Report<'_>) {
    if rule.names.iter().any(|name| name == thrown.callee) {
        report.report_at(
            thrown.throw.start_byte(),
            format!(
                "{} is a too generic Exception. Prefer throwing specific exceptions that indicate a specific error case.",
                thrown.callee
            ),
        );
    }
}

fn without_message(
    rule: &ThrowRule,
    _: &SourceFile,
    thrown: &Thrown<'_, '_>,
    report: &mut Report<'_>,
) {
    if rule.names.iter().any(|name| name == thrown.callee) && thrown.arguments().is_empty() {
        report.report_at(
            thrown.call.start_byte(),
            "A call to the default constructor of an exception was detected. Instead one of the constructor overloads should be called. This allows to provide more meaningful exceptions.",
        );
    }
}

fn use_check_or_error(
    _: &ThrowRule,
    _: &SourceFile,
    thrown: &Thrown<'_, '_>,
    report: &mut Report<'_>,
) {
    if is_named(thrown.callee, "IllegalStateException") && thrown.has_only_a_message() {
        report.report_at(
            thrown.throw.start_byte(),
            "Use check() or error() instead of throwing an IllegalStateException.",
        );
    }
}

/// Whether `throw` is a branch of an `if`, alone in its braces or not.
fn is_if_branch(throw: Node<'_>) -> bool {
    let Some(parent) = throw.parent() else {
        return false;
    };
    if parent.kind() == "if_expression" {
        return true;
    }
    let is_alone = parent.kind() == "block"
        && code_children(parent)
            .iter()
            .filter(|child| child.is_named())
            .count()
            == 1;
    is_alone
        && parent
            .parent()
            .is_some_and(|above| above.kind() == "if_expression")
}

fn use_require(_: &ThrowRule, _: &SourceFile, thrown: &Thrown<'_, '_>, report: &mut Report<'_>) {
    let is_candidate = is_named(thrown.callee, "IllegalArgumentException")
        && thrown.has_only_a_message()
        && is_if_branch(thrown.throw);
    if is_candidate {
        report.report_at(
            thrown.throw.start_byte(),
            "Use require() instead of throwing an IllegalArgumentException.",
        );
    }
}

fn from_finally(_: &ThrowRule, _: &SourceFile, thrown: &Thrown<'_, '_>, report: &mut Report<'_>) {
    let Some(finally) = ancestor_of_kind(thrown.throw, &["finally_block"]) else {
        return;
    };
    let is_guarded = ancestor_of_kind(thrown.throw, &["try_expression"])
        .is_some_and(|attempt| attempt.start_byte() > finally.start_byte());
    if !is_guarded {
        report.report_at(
            thrown.throw.start_byte(),
            "Do not throw an exception within a finally statement. This can discard exceptions and is confusing.",
        );
    }
}

impl Rule for ThrowRule {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if self.is_test_excluded && is_test_path(&file.path) {
            return;
        }
        each_node(file.root(), &mut |node| {
            if let Some(thrown) = Thrown::parse(file, node) {
                (self.report_throw)(self, file, &thrown, report);
            }
        });
    }
}

/// The names a rule lists under `key`, or `defaults`.
fn listed(config: &Config, rule: &str, key: &str, defaults: &[&str]) -> Vec<String> {
    let found = config.detekt.rule(rule);
    let names = found
        .as_ref()
        .map_or_else(Vec::new, |settings| settings.strings(key));
    if names.is_empty() {
        return defaults.iter().map(|name| (*name).to_owned()).collect();
    }
    names.into_iter().map(str::to_owned).collect()
}

/// The functions that must not throw, unless the config lists others.
const UNEXPECTED_METHODS: [&str; 4] = ["equals", "finalize", "hashCode", "toString"];

/// The rules of this module.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let plain = |id, is_test_excluded, report_throw| ThrowRule {
        id,
        is_test_excluded,
        names: Vec::new(),
        report_throw,
    };
    vec![
        Box::new(ThrowRule {
            names: listed(
                config,
                "TooGenericExceptionThrown",
                "exceptionNames",
                &["Error", "Exception", "RuntimeException", "Throwable"],
            ),
            ..plain("TooGenericExceptionThrown", false, too_generic)
        }),
        Box::new(ThrowRule {
            names: listed(
                config,
                "ThrowingExceptionsWithoutMessageOrCause",
                "exceptions",
                &[
                    "ArrayIndexOutOfBoundsException",
                    "Exception",
                    "IllegalArgumentException",
                    "IllegalMonitorStateException",
                    "IllegalStateException",
                    "IndexOutOfBoundsException",
                    "NullPointerException",
                    "RuntimeException",
                    "Throwable",
                ],
            ),
            ..plain(
                "ThrowingExceptionsWithoutMessageOrCause",
                true,
                without_message,
            )
        }),
        Box::new(plain("UseCheckOrError", false, use_check_or_error)),
        Box::new(plain("UseRequire", false, use_require)),
        Box::new(plain("ThrowingExceptionFromFinally", false, from_finally)),
        Box::new(ThrowsCount {
            max: config
                .detekt
                .rule("ThrowsCount")
                .map_or(2, |found| found.usize("max", 2)),
            is_guard_excluded: config
                .detekt
                .rule("ThrowsCount")
                .is_some_and(|found| found.bool("excludeGuardClauses", false)),
        }),
        Box::new(ExceptionRaisedInUnexpectedLocation {
            methods: listed(
                config,
                "ExceptionRaisedInUnexpectedLocation",
                "methodNames",
                &UNEXPECTED_METHODS,
            ),
        }),
    ]
}

/// The `throw`s of a function, not counting those of functions declared inside it.
fn throws_of(function: Node<'_>) -> Vec<Node<'_>> {
    let mut found = Vec::new();
    each_node(function, &mut |node| {
        let is_own = node.kind() == "throw_expression"
            && ancestor_of_kind(node, &["function_declaration"])
                .is_some_and(|owner| owner.id() == function.id());
        if is_own {
            found.push(node);
        }
    });
    found
}

struct ThrowsCount {
    max: usize,
    is_guard_excluded: bool,
}

impl Rule for ThrowsCount {
    fn id(&self) -> &'static str {
        "ThrowsCount"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if self.is_guard_excluded {
            return;
        }
        each_node(file.root(), &mut |node| {
            if node.kind() != "function_declaration" || has_modifier(file, node, "override") {
                return;
            }
            // detekt counts in the statements of a block, not in `= expression`
            let has_block = child_of_kind(node, "function_body")
                .is_some_and(|body| child_of_kind(body, "block").is_some());
            let Some(name) = name_node(node).filter(|_| has_block) else {
                return;
            };
            let count = throws_of(node).len();
            if count > self.max {
                report.report_at(
                    name.start_byte(),
                    format!(
                        "Too many throw statements in the function {}. The maximum number of allowed throw statements is {}.",
                        file.text_of(name),
                        self.max
                    ),
                );
            }
        });
    }
}

struct ExceptionRaisedInUnexpectedLocation {
    methods: Vec<String>,
}

impl Rule for ExceptionRaisedInUnexpectedLocation {
    fn id(&self) -> &'static str {
        "ExceptionRaisedInUnexpectedLocation"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let Some(name) = name_node(node).filter(|_| node.kind() == "function_declaration")
            else {
                return;
            };
            let is_listed = self
                .methods
                .iter()
                .any(|method| method == file.text_of(name));
            if is_listed && !throws_of(node).is_empty() {
                report.report_at(
                    name.start_byte(),
                    "This method is not expected to throw exceptions. This can cause weird behavior.",
                );
            }
        });
    }
}
