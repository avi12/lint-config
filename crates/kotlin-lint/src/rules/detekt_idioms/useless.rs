//! `UselessCallOnNotNull`: a null fallback on what the file shows is never null.

use tree_sitter::Node;

use super::syntax::{Call, argument_value, binary, each_sound_node};
use super::types::{Kind, infer, is_extended, is_shadowed};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// Reports calls that only matter for a nullable value.
pub(super) struct UselessCallOnNotNull;

/// Whether `value` can never be null, as far as the file shows.
fn is_never_null(file: &SourceFile, value: Node<'_>) -> bool {
    if let Some((left, "+", _)) = binary(file, value) {
        return is_never_null(file, left);
    }
    infer(file, value).is_some_and(|typed| !typed.is_nullable)
}

/// Whether the library declares `name` for a nullable receiver of family `kind`.
fn has_fallback(name: &str, kind: Kind) -> bool {
    let is_container = matches!(
        kind,
        Kind::List
            | Kind::MutableList
            | Kind::Set
            | Kind::MutableSet
            | Kind::Collection
            | Kind::Map
            | Kind::MutableMap
            | Kind::Array
    );
    match name {
        "orEmpty" => is_container || matches!(kind, Kind::String | Kind::Sequence),
        "isNullOrEmpty" => is_container || matches!(kind, Kind::String | Kind::CharSequence),
        "isNullOrBlank" => matches!(kind, Kind::String | Kind::CharSequence),
        _ => false,
    }
}

impl Rule for UselessCallOnNotNull {
    fn id(&self) -> &'static str {
        "UselessCallOnNotNull"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let Some(call) = Call::read(file, node) else {
                return;
            };
            let name = file.text_of(call.callee);
            let Some(receiver) = call.receiver else {
                let is_list = name == "listOfNotNull"
                    && call.lambda.is_none()
                    && call.arguments.iter().all(|argument| {
                        argument_value(*argument).is_some_and(|value| {
                            value.kind() == "spread_expression" || is_never_null(file, value)
                        })
                    });
                if is_list && !is_shadowed(file, name) {
                    report.report_at(
                        call.callee.start_byte(),
                        "Replace listOfNotNull with listOf",
                    );
                }
                return;
            };
            let is_useless = call.is_bare()
                && infer(file, receiver)
                    .is_some_and(|typed| !typed.is_nullable && has_fallback(name, typed.kind));
            if !is_useless || is_extended(file, name) {
                return;
            }
            let message = match name {
                "isNullOrEmpty" => "Replace isNullOrEmpty with isEmpty",
                "isNullOrBlank" => "Replace isNullOrBlank with isBlank",
                _ => "Remove redundant call to orEmpty",
            };
            report.report_at(node.start_byte(), message);
        });
    }
}
