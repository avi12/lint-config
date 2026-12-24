//! The `empty-blocks` rules: a `{ }` that holds nothing, not even a comment.

use tree_sitter::Node;

use super::shared::{ancestor_of_kind, child_of_kind, code_children, each_node, has_modifier};
use crate::config::Config;
use crate::finding::Tool;
use crate::pattern::Pattern;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Finds what one rule reports on `node`, as byte offsets.
type Locate = fn(&EmptyContext<'_>, Node<'_>) -> Option<usize>;

/// What a locator may need to read.
struct EmptyContext<'file> {
    file: &'file SourceFile,
    allowed_catch_name: &'file Pattern,
    is_override_ignored: bool,
}

/// One `Empty*` rule: its detekt name and where it looks.
pub(super) struct EmptyBlock {
    id: &'static str,
    locate: Locate,
    allowed_catch_name: Pattern,
    is_override_ignored: bool,
}

/// Whether a `{ }` node holds nothing between its braces, comments included.
fn is_blank(block: Node<'_>) -> bool {
    let mut cursor = block.walk();
    block
        .children(&mut cursor)
        .all(|child| matches!(child.kind(), "{" | "}"))
}

/// The start of `body` when it is a blank `kind` node.
fn blank(body: Option<Node<'_>>, kinds: &[&str]) -> Option<usize> {
    let node = body.filter(|found| kinds.contains(&found.kind()) && is_blank(*found))?;
    Some(node.start_byte())
}

/// The child that follows the first child of kind `keyword`.
fn after<'tree>(node: Node<'tree>, keyword: &str) -> Option<Node<'tree>> {
    let children = code_children(node);
    let index = children.iter().position(|child| child.kind() == keyword)?;
    children.get(index + 1).copied()
}

fn function(context: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    let is_function = node.kind() == "function_declaration";
    let is_skipped = has_modifier(context.file, node, "open")
        || (context.is_override_ignored && has_modifier(context.file, node, "override"));
    if !is_function || is_skipped {
        return None;
    }
    // A function with a body in an interface is a default, which detekt leaves alone
    let is_default = ancestor_of_kind(node, &["class_declaration"])
        .is_some_and(|class| child_of_kind(class, "interface").is_some());
    let body = child_of_kind(node, "function_body").filter(|_| !is_default)?;
    blank(child_of_kind(body, "block"), &["block"])
}

fn if_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "if_expression" {
        return None;
    }
    let children = code_children(node);
    let index = children.iter().position(|child| child.kind() == ")")?;
    blank(children.get(index + 1).copied(), &["block"])
}

fn else_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "if_expression" {
        return None;
    }
    blank(after(node, "else"), &["block"])
}

fn catch_block(context: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "catch_block" {
        return None;
    }
    let name = code_children(node)
        .iter()
        .find(|child| child.kind() == "identifier")
        .map(|child| context.file.text_of(*child))?;
    if context.allowed_catch_name.matches_whole(name) {
        return None;
    }
    blank(child_of_kind(node, "block"), &["block"])
}

fn try_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "try_expression" {
        return None;
    }
    blank(after(node, "try"), &["block"])
}

fn finally_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "finally_block" {
        return None;
    }
    blank(child_of_kind(node, "block"), &["block"])
}

fn loop_block(kind: &str, node: Node<'_>) -> Option<usize> {
    if node.kind() != kind {
        return None;
    }
    let keyword = if kind == "do_while_statement" {
        "do"
    } else {
        ")"
    };
    blank(after(node, keyword), &["block"])
}

fn for_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    loop_block("for_statement", node)
}

fn while_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    loop_block("while_statement", node)
}

fn do_while_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    loop_block("do_while_statement", node)
}

fn when_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    let has_entry = code_children(node)
        .iter()
        .any(|child| child.kind() == "when_entry");
    (node.kind() == "when_expression" && !has_entry).then(|| node.start_byte())
}

fn class_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    let is_type = matches!(
        node.kind(),
        "class_declaration" | "object_declaration" | "companion_object"
    );
    if !is_type {
        return None;
    }
    let body = child_of_kind(node, "class_body").or_else(|| child_of_kind(node, "enum_class_body"));
    blank(body, &["class_body", "enum_class_body"])
}

fn init_block(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "anonymous_initializer" {
        return None;
    }
    blank(child_of_kind(node, "block"), &["block"])
}

fn secondary_constructor(_: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "secondary_constructor" {
        return None;
    }
    blank(child_of_kind(node, "block"), &["block"])
}

fn default_constructor(context: &EmptyContext<'_>, node: Node<'_>) -> Option<usize> {
    if node.kind() != "primary_constructor" {
        return None;
    }
    let parameters = child_of_kind(node, "class_parameters")?;
    let has_parameters = !code_children(parameters)
        .iter()
        .all(|child| matches!(child.kind(), "(" | ")"));
    let is_plain = child_of_kind(node, "modifiers").is_none();
    // `expect` and `actual` classes need the explicit constructor
    let is_multiplatform = node.parent().is_some_and(|class| {
        ["expect", "actual"]
            .iter()
            .any(|word| has_modifier(context.file, class, word))
    });
    // A secondary constructor that delegates to `this()` calls it
    let is_called = node
        .parent()
        .is_some_and(|class| context.file.text_of(class).contains(": this()"));
    (!has_parameters && is_plain && !is_multiplatform && !is_called).then(|| node.start_byte())
}

/// The rules of the family, each with how it finds an empty block.
const LOCATORS: [(&str, Locate); 14] = [
    ("EmptyFunctionBlock", function),
    ("EmptyIfBlock", if_block),
    ("EmptyElseBlock", else_block),
    ("EmptyCatchBlock", catch_block),
    ("EmptyTryBlock", try_block),
    ("EmptyFinallyBlock", finally_block),
    ("EmptyForBlock", for_block),
    ("EmptyWhileBlock", while_block),
    ("EmptyDoWhileBlock", do_while_block),
    ("EmptyWhenBlock", when_block),
    ("EmptyClassBlock", class_block),
    ("EmptyInitBlock", init_block),
    ("EmptySecondaryConstructor", secondary_constructor),
    ("EmptyDefaultConstructor", default_constructor),
];

/// What detekt allows as a catch parameter name when the config says nothing.
const DEFAULT_CATCH_NAME: &str = "_|(ignore|expected).*";

/// Every empty-block rule built from `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let rule = config.detekt.rule("EmptyCatchBlock");
    let catch_name = rule.as_ref().map_or(DEFAULT_CATCH_NAME, |found| {
        found.string("allowedExceptionNameRegex", DEFAULT_CATCH_NAME)
    });
    let is_override_ignored = config
        .detekt
        .rule("EmptyFunctionBlock")
        .is_some_and(|found| found.bool("ignoreOverridden", false));
    let mut rules: Vec<Box<dyn Rule>> = Vec::new();
    for (id, locate) in LOCATORS {
        rules.push(Box::new(EmptyBlock {
            id,
            locate,
            allowed_catch_name: Pattern::new(catch_name),
            is_override_ignored,
        }));
    }
    rules.push(Box::new(EmptyKtFile));
    rules
}

impl Rule for EmptyBlock {
    fn id(&self) -> &'static str {
        self.id
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let context = EmptyContext {
            file,
            allowed_catch_name: &self.allowed_catch_name,
            is_override_ignored: self.is_override_ignored,
        };
        let message = match self.id {
            "EmptyCatchBlock" => {
                "Empty catch block detected. If the exception can be safely ignored, name the exception according to one of the exemptions as per the configuration of this rule."
            }
            _ => "This empty block of code can be removed.",
        };
        each_node(file.root(), &mut |node| {
            if let Some(offset) = (self.locate)(&context, node) {
                report.report_at(offset, message);
            }
        });
    }
}

struct EmptyKtFile;

impl Rule for EmptyKtFile {
    fn id(&self) -> &'static str {
        "EmptyKtFile"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        if file.text.trim().is_empty() {
            report.report_at(
                0,
                format!("The empty Kotlin file {} can be removed.", file.path),
            );
        }
    }
}
