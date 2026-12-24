//! The exceptions rules that read a `catch` clause.

use tree_sitter::Node;

use super::caught_names::{is_in_template, is_jdk_type};
use super::shared::{ancestor_of_kind, child_of_kind, code_children, each_node, is_test_path};
use crate::config::Config;
use crate::finding::Tool;
use crate::pattern::Pattern;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// What detekt allows as a catch parameter name when the config says nothing.
const DEFAULT_ALLOWED_NAME: &str = "_|(ignore|expected).*";

/// The caught exception of a `catch (name: Type) { body }`.
struct Catch<'file, 'tree> {
    name: Node<'tree>,
    type_text: &'file str,
    body: Node<'tree>,
}

impl<'file, 'tree> Catch<'file, 'tree> {
    fn parse(file: &'file SourceFile, clause: Node<'tree>) -> Option<Self> {
        if clause.kind() != "catch_block" {
            return None;
        }
        let name = child_of_kind(clause, "identifier")?;
        let type_node = child_of_kind(clause, "user_type")?;
        let body = child_of_kind(clause, "block")?;
        Some(Self {
            name,
            type_text: file.text_of(type_node),
            body,
        })
    }

    fn name_text(&self, file: &SourceFile) -> String {
        file.text_of(self.name).to_owned()
    }

    /// The first statement of the body.
    fn first_statement(&self) -> Option<Node<'tree>> {
        code_children(self.body).into_iter().find(Node::is_named)
    }
}

/// The caught exception of the `catch` clause around `node`, if there is one.
fn enclosing_catch<'file, 'tree>(
    file: &'file SourceFile,
    node: Node<'tree>,
) -> Option<Catch<'file, 'tree>> {
    let clause = ancestor_of_kind(node, &["catch_block"])?;
    Catch::parse(file, clause)
}

fn allowed_name(config: &Config, rule: &str) -> Pattern {
    let found = config.detekt.rule(rule);
    let source = found.as_ref().map_or(DEFAULT_ALLOWED_NAME, |settings| {
        settings.string("allowedExceptionNameRegex", DEFAULT_ALLOWED_NAME)
    });
    Pattern::new(source)
}

/// A rule over each `catch` clause; `report_catch` reports what it finds.
pub(super) struct CatchRule {
    id: &'static str,
    is_test_excluded: bool,
    allowed: Pattern,
    names: Vec<String>,
    report_catch: fn(&CatchRule, &SourceFile, &Catch<'_, '_>, &mut Report<'_>),
}

fn too_generic(
    rule: &CatchRule,
    file: &SourceFile,
    caught: &Catch<'_, '_>,
    report: &mut Report<'_>,
) {
    let is_generic = rule.names.iter().any(|name| name == caught.type_text);
    if is_generic && !rule.allowed.matches_whole(&caught.name_text(file)) {
        report.report_at(
            caught.name.start_byte(),
            "The caught exception is too generic. Prefer catching specific exceptions to the case that is currently handled.",
        );
    }
}

/// Whether `reference` is only used to read a part of the exception (`e.message`).
fn is_partial_use(reference: Node<'_>) -> bool {
    let parent = reference.parent();
    parent.is_some_and(|node| {
        node.kind() == "navigation_expression"
            && node
                .child(0)
                .is_some_and(|first| first.id() == reference.id())
    })
}

/// Whether `value` is a member of `name` or a call of one (`name.cause`, `name.unwrap()`).
fn is_chain_of(file: &SourceFile, value: Node<'_>, name: &str) -> bool {
    let mut current = value;
    while matches!(current.kind(), "call_expression" | "navigation_expression") {
        let Some(first) = current.child(0) else {
            return false;
        };
        current = first;
    }
    current.kind() == "identifier" && file.text_of(current) == name
}

fn references<'tree>(file: &SourceFile, scope: Node<'tree>, name: &str) -> Vec<Node<'tree>> {
    let mut found = Vec::new();
    each_node(scope, &mut |node| {
        if node.kind() == "identifier" && file.text_of(node) == name {
            found.push(node);
        }
    });
    found
}

fn swallowed(rule: &CatchRule, file: &SourceFile, caught: &Catch<'_, '_>, report: &mut Report<'_>) {
    let name = caught.name_text(file);
    let is_ignored_type = rule.names.iter().any(|ignored| ignored == caught.type_text);
    if is_ignored_type || rule.allowed.matches_whole(&name) {
        return;
    }
    let uses = references(file, caught.body, &name);
    let mut is_swallowed = uses.is_empty() && !is_in_template(file.text_of(caught.body), &name);
    each_node(caught.body, &mut |node| {
        if node.kind() != "throw_expression" {
            return;
        }
        let in_throw = references(file, node, &name);
        // `throw failure.targetException` hands on what the exception carries
        let is_member_thrown = code_children(node)
            .into_iter()
            .find(Node::is_named)
            .is_some_and(|value| is_chain_of(file, value, &name));
        if is_member_thrown {
            return;
        }
        if !in_throw.is_empty() && in_throw.iter().all(|reference| is_partial_use(*reference)) {
            is_swallowed = true;
        }
    });
    if is_swallowed {
        report.report_at(
            caught.name.start_byte(),
            "The caught exception is swallowed. The original exception could be lost.",
        );
    }
}

/// The thrown expression of `statement` when it is a `throw`.
fn thrown(statement: Option<Node<'_>>) -> Option<(Node<'_>, Node<'_>)> {
    let throw = statement.filter(|node| node.kind() == "throw_expression")?;
    let value = code_children(throw).into_iter().find(Node::is_named)?;
    Some((throw, value))
}

fn rethrow(_: &CatchRule, file: &SourceFile, caught: &Catch<'_, '_>, report: &mut Report<'_>) {
    let Some((throw, value)) = thrown(caught.first_statement()) else {
        return;
    };
    // Only the last catches of a `try` count: an earlier rethrow keeps what follows from catching it
    let block = caught.body.parent();
    let is_followed_by_work = std::iter::successors(block, Node::next_named_sibling)
        .skip(1)
        .filter_map(|node| Catch::parse(file, node))
        .any(|later| {
            thrown(later.first_statement())
                .is_none_or(|(_, value)| file.text_of(value) != later.name_text(file))
        });
    let is_same = value.kind() == "identifier" && file.text_of(value) == caught.name_text(file);
    if is_same && !is_followed_by_work {
        report.report_at(
            throw.start_byte(),
            "Do not rethrow a caught exception of the same type.",
        );
    }
}

fn wrapped_same_type(
    _: &CatchRule,
    file: &SourceFile,
    caught: &Catch<'_, '_>,
    report: &mut Report<'_>,
) {
    let Some((throw, call)) = thrown(caught.first_statement()) else {
        return;
    };
    let is_same_type = call.kind() == "call_expression"
        && call
            .child(0)
            .is_some_and(|callee| file.text_of(callee) == caught.type_text);
    let name = caught.name_text(file);
    // Only the lone argument counts: with a message beside it the new instance says more
    let is_wrapping = child_of_kind(call, "value_arguments").is_some_and(|arguments| {
        let mut passed = code_children(arguments)
            .into_iter()
            .filter(|argument| argument.kind() == "value_argument");
        passed
            .next()
            .is_some_and(|argument| file.text_of(argument) == name)
            && passed.next().is_none()
    });
    if is_same_type && is_wrapping {
        report.report_at(
            throw.start_byte(),
            "Avoid catch blocks that rethrow a caught exception wrapped inside a new instance of the same exception.",
        );
    }
}

fn instance_of(_: &CatchRule, file: &SourceFile, caught: &Catch<'_, '_>, report: &mut Report<'_>) {
    let name = caught.name_text(file);
    each_node(caught.body, &mut |node| {
        let is_check = node.kind() == "is_expression"
            && node.child(0).is_some_and(|left| file.text_of(left) == name)
            && node
                .named_child(1)
                .is_some_and(|checked| !is_jdk_type(file, file.text_of(checked)));
        if is_check {
            report.report_at(
                node.start_byte(),
                "Instead of catching for a general exception type and checking for a specific exception type, use multiple catch blocks.",
            );
        }
    });
}

impl Rule for CatchRule {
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
            if let Some(caught) = Catch::parse(file, node) {
                (self.report_catch)(self, file, &caught, report);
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

/// The rules of this module.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let plain = |id, is_test_excluded, report_catch| CatchRule {
        id,
        is_test_excluded,
        allowed: Pattern::new(DEFAULT_ALLOWED_NAME),
        names: Vec::new(),
        report_catch,
    };
    vec![
        Box::new(CatchRule {
            allowed: allowed_name(config, "TooGenericExceptionCaught"),
            names: listed(
                config,
                "TooGenericExceptionCaught",
                "exceptionNames",
                &[
                    "ArrayIndexOutOfBoundsException",
                    "Error",
                    "Exception",
                    "IllegalMonitorStateException",
                    "IndexOutOfBoundsException",
                    "NullPointerException",
                    "RuntimeException",
                    "Throwable",
                ],
            ),
            ..plain("TooGenericExceptionCaught", true, too_generic)
        }),
        Box::new(CatchRule {
            allowed: allowed_name(config, "SwallowedException"),
            names: listed(
                config,
                "SwallowedException",
                "ignoredExceptionTypes",
                &[
                    "InterruptedException",
                    "MalformedURLException",
                    "NumberFormatException",
                    "ParseException",
                ],
            ),
            ..plain("SwallowedException", false, swallowed)
        }),
        Box::new(plain("RethrowCaughtException", false, rethrow)),
        Box::new(plain(
            "ThrowingNewInstanceOfSameException",
            false,
            wrapped_same_type,
        )),
        Box::new(plain("InstanceOfCheckForException", true, instance_of)),
        Box::new(PrintStackTrace),
    ]
}

struct PrintStackTrace;

impl Rule for PrintStackTrace {
    fn id(&self) -> &'static str {
        "PrintStackTrace"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_node(file.root(), &mut |node| {
            let Some((receiver, selector)) = qualified_call(node) else {
                return;
            };
            let receiver_text = file.text_of(receiver);
            let is_stack_trace = file.text_of(selector) == "printStackTrace"
                && enclosing_catch(file, node)
                    .is_some_and(|caught| caught.name_text(file) == receiver_text);
            if is_stack_trace {
                report.report_at(
                    node.start_byte(),
                    "Do not print a stack trace. These debug statements should be removed or replaced with a logger.",
                );
            }
            if receiver_text == "Thread" && file.text_of(selector) == "dumpStack" {
                report.report_at(
                    selector.start_byte(),
                    "Do not print a stack trace. These debug statements should be removed or replaced with a logger.",
                );
            }
        });
    }
}

/// The receiver and the called name of `receiver.name(...)`.
pub(super) fn qualified_call(call: Node<'_>) -> Option<(Node<'_>, Node<'_>)> {
    if call.kind() != "call_expression" {
        return None;
    }
    let callee = call
        .child(0)
        .filter(|node| node.kind() == "navigation_expression")?;
    let receiver = callee.child(0)?;
    let selector = code_children(callee).last().copied()?;
    Some((receiver, selector))
}
