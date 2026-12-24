//! Steps of a collection chain that do nothing of their own: `UnnecessaryFilter` and
//! `RedundantHigherOrderMapUsage`.

use tree_sitter::Node;

use super::syntax::{
    Call, child_of_kind, each_sound_node, named_children, navigation, statements, walk,
};
use super::types::{Kind, infer, is_extended};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules() -> [Box<dyn Rule>; 2] {
    [Box::new(UnnecessaryFilter), Box::new(RedundantMap)]
}

/// The call that `node` reads something from, and the name of what it reads.
fn follow_up<'f, 't>(file: &'f SourceFile, node: Node<'t>) -> Option<(Node<'t>, &'f str)> {
    if let Some(call) = Call::read(file, node) {
        let name = file.text_of(call.callee);
        let is_terminal =
            name == "count" || (matches!(name, "isEmpty" | "isNotEmpty") && call.is_bare());
        return is_terminal.then_some((call.receiver?, name));
    }
    let (receiver, _, member) = navigation(file, node)?;
    let is_called = node
        .parent()
        .is_some_and(|parent| parent.kind() == "call_expression");
    (file.text_of(member) == "size" && !is_called).then_some((receiver, "size"))
}

/// Whether detekt sees `filter` on `kind` followed by `terminal` as one step.
fn is_one_step(kind: Kind, terminal: &str) -> bool {
    match kind {
        Kind::List
        | Kind::MutableList
        | Kind::Set
        | Kind::MutableSet
        | Kind::Collection
        | Kind::Iterable => true,
        Kind::Array => matches!(terminal, "size" | "count"),
        Kind::Sequence | Kind::Map | Kind::MutableMap => terminal == "count",
        _ => false,
    }
}

struct UnnecessaryFilter;

impl Rule for UnnecessaryFilter {
    fn id(&self) -> &'static str {
        "UnnecessaryFilter"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let Some((source, terminal)) = follow_up(file, node) else {
                return;
            };
            let Some(filter) = Call::read(file, source) else {
                return;
            };
            let Some(lambda) = filter.any_lambda() else {
                return;
            };
            let is_filter = file.text_of(filter.callee) == "filter";
            let fits = filter
                .receiver
                .and_then(|receiver| infer(file, receiver))
                .is_some_and(|typed| is_one_step(typed.kind, terminal));
            if !is_filter || !fits || is_extended(file, "filter") {
                return;
            }
            let better = match terminal {
                "isEmpty" => "any",
                "isNotEmpty" => "none",
                _ => "count",
            };
            let body = file.text_of(lambda);
            report.report_at(
                filter.callee.start_byte(),
                format!("'filter {body}' can be replaced by '{better} {body}'"),
            );
        });
    }
}

/// Whether `node` is the plain name `name`, or a `return@` of it.
fn gives_back(file: &SourceFile, node: Node<'_>, name: &str) -> bool {
    let value = if node.kind() == "return_expression" {
        named_children(node).last().copied()
    } else {
        Some(node)
    };
    value.is_some_and(|found| found.kind() == "identifier" && file.text_of(found) == name)
}

/// The name the lambda of a `map` hands its element to.
fn element_name<'f>(file: &'f SourceFile, lambda: Node<'_>) -> Option<&'f str> {
    let Some(parameters) = child_of_kind(lambda, "lambda_parameters") else {
        return Some("it");
    };
    let [only] = named_children(parameters)[..] else {
        return None;
    };
    child_of_kind(only, "identifier").map(|name| file.text_of(name))
}

/// The statement count of a lambda every way out of which hands back its element.
fn identity_statements(file: &SourceFile, lambda: Node<'_>) -> Option<usize> {
    let name = element_name(file, lambda)?;
    let body = statements(lambda);
    let is_last_element = body
        .last()
        .is_some_and(|last| gives_back(file, *last, name));
    let mut returns_element = true;
    walk(lambda, &mut |node| {
        if node.kind() == "return_expression" && file.text_of(node).starts_with("return@") {
            returns_element &= gives_back(file, node, name);
        }
    });
    (is_last_element && returns_element).then_some(body.len())
}

struct RedundantMap;

impl Rule for RedundantMap {
    fn id(&self) -> &'static str {
        "RedundantHigherOrderMapUsage"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let Some(call) = Call::read(file, node) else {
                return;
            };
            if file.text_of(call.callee) != "map" {
                return;
            }
            let Some(count) = call
                .any_lambda()
                .and_then(|lambda| identity_statements(file, lambda))
            else {
                return;
            };
            let Some(typed) = call.receiver.and_then(|receiver| infer(file, receiver)) else {
                return;
            };
            let is_set = matches!(typed.kind, Kind::Set | Kind::MutableSet);
            let is_known =
                is_set || matches!(typed.kind, Kind::List | Kind::MutableList | Kind::Sequence);
            if !is_known || is_extended(file, "map") {
                return;
            }
            let message = if count > 1 {
                "This 'map' call can be replaced with 'onEach' or 'forEach'."
            } else if is_set {
                "This 'map' call can be replaced with 'toList'."
            } else {
                "This 'map' call can be removed."
            };
            report.report_at(call.callee.start_byte(), message);
        });
    }
}
