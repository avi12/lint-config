//! `UseIsNullOrEmpty` and `UseOrEmpty`: the empty value handled by hand.

use tree_sitter::Node;

use super::syntax::{Call, binary, each_sound_node, named_children, navigation, null_comparison};
use super::types::{Kind, Typed, infer, is_shadowed};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules() -> [Box<dyn Rule>; 2] {
    [Box::new(UseIsNullOrEmpty), Box::new(UseOrEmpty)]
}

/// Whether the node is the number zero.
fn is_zero(file: &SourceFile, node: Node<'_>) -> bool {
    node.kind() == "number_literal" && file.text_of(node) == "0"
}

/// Whether `node` is `name.function()`.
fn is_own_call(file: &SourceFile, node: Node<'_>, name: &str, function: &str) -> bool {
    Call::read(file, node).is_some_and(|call| {
        let is_own = call
            .receiver
            .is_some_and(|receiver| file.text_of(receiver) == name);
        is_own && call.is_bare() && file.text_of(call.callee) == function
    })
}

/// Whether `side` measures `name`: `name.size`, `name.length` or `name.count()`.
fn is_measure(file: &SourceFile, side: Node<'_>, name: &str, kind: Kind) -> bool {
    if is_own_call(file, side, name, "count") {
        return true;
    }
    let Some((receiver, ".", member)) = navigation(file, side) else {
        return false;
    };
    let is_right_property = match file.text_of(member) {
        "size" => kind != Kind::String,
        "length" => kind == Kind::String,
        _ => false,
    };
    is_right_property && file.text_of(receiver) == name
}

/// Whether `node` asks if `name`, of family `kind`, holds nothing.
fn is_emptiness_check(file: &SourceFile, node: Node<'_>, name: &str, kind: Kind) -> bool {
    if is_own_call(file, node, name, "isEmpty") {
        return true;
    }
    let Some((left, "==", right)) = binary(file, node) else {
        return false;
    };
    let is_blank =
        kind == Kind::String && file.text_of(left) == name && file.text_of(right) == "\"\"";
    is_blank
        || (is_zero(file, right) && is_measure(file, left, name, kind))
        || (is_zero(file, left) && is_measure(file, right, name, kind))
}

struct UseIsNullOrEmpty;

impl Rule for UseIsNullOrEmpty {
    fn id(&self) -> &'static str {
        "UseIsNullOrEmpty"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let Some((left, "||", right)) = binary(file, node) else {
                return;
            };
            let Some((value, "==")) = null_comparison(file, left) else {
                return;
            };
            if value.kind() != "identifier" {
                return;
            }
            let Some(typed) = infer(file, value) else {
                return;
            };
            let is_covered = typed.is_nullable
                && !matches!(
                    typed.kind,
                    Kind::CharSequence
                        | Kind::Iterable
                        | Kind::Sequence
                        | Kind::PrimitiveArray
                        | Kind::Range
                        | Kind::Primitive
                );
            if is_covered && is_emptiness_check(file, right, file.text_of(value), typed.kind) {
                let text = file.text_of(node);
                report.report_at(
                    node.start_byte(),
                    format!("This '{text}' can be replaced with 'isNullOrEmpty()' call"),
                );
            }
        });
    }
}

/// The builders whose empty result `orEmpty()` of `kind` gives.
fn empty_builders(kind: Kind) -> &'static [&'static str] {
    match kind {
        Kind::List | Kind::MutableList => &["emptyList", "listOf"],
        Kind::Set | Kind::MutableSet => &["emptySet", "setOf"],
        Kind::Map | Kind::MutableMap => &["emptyMap", "mapOf"],
        Kind::Array => &["emptyArray", "arrayOf"],
        Kind::Sequence => &["emptySequence", "sequenceOf"],
        _ => &[],
    }
}

/// The type of the left side of `?:`, when it is a name or `this.name` proven nullable.
fn nullable_name(file: &SourceFile, node: Node<'_>) -> Option<Typed> {
    let target = if node.kind() == "parenthesized_expression" {
        named_children(node).first().copied()?
    } else {
        node
    };
    let is_name = target.kind() == "identifier"
        || navigation(file, target)
            .is_some_and(|(receiver, _, _)| receiver.kind() == "this_expression");
    let typed = infer(file, target)?;
    (is_name && typed.is_nullable).then_some(typed)
}

/// The left side and the builder of `left ?: builder()` (empty for an empty string), also in the
/// shape the grammar gives `left ?: builder<T>()`: a call of the whole elvis.
fn elvis_of<'f, 't>(file: &'f SourceFile, node: Node<'t>) -> Option<(Node<'t>, &'f str)> {
    if let Some((left, "?:", right)) = binary(file, node) {
        if matches!(file.text_of(right), "\"\"" | "\"\"\"\"\"\"") {
            return Some((left, ""));
        }
        let call = Call::read(file, right)?;
        let is_plain = call.receiver.is_none() && call.is_bare();
        return is_plain.then(|| (left, file.text_of(call.callee)));
    }
    let [elvis, types, arguments] = named_children(node)[..] else {
        return None;
    };
    let is_empty_call = node.kind() == "call_expression"
        && types.kind() == "type_arguments"
        && named_children(arguments).is_empty();
    let (left, "?:", name) = binary(file, elvis)? else {
        return None;
    };
    is_empty_call.then(|| (left, file.text_of(name)))
}

struct UseOrEmpty;

impl Rule for UseOrEmpty {
    fn id(&self) -> &'static str {
        "UseOrEmpty"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let Some((left, builder)) = elvis_of(file, node) else {
                return;
            };
            let Some(typed) = nullable_name(file, left) else {
                return;
            };
            let is_match = if builder.is_empty() {
                typed.kind == Kind::String
            } else {
                empty_builders(typed.kind).contains(&builder) && !is_shadowed(file, builder)
            };
            if is_match {
                let shown = file
                    .text_of(node)
                    .split_once("?:")
                    .map_or("", |(_, right)| right.trim());
                report.report_at(
                    node.start_byte(),
                    format!("This '?: {shown}' can be replaced with 'orEmpty()' call"),
                );
            }
        });
    }
}
