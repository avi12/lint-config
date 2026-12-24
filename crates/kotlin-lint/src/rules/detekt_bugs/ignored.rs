//! `IgnoredReturnValue`: a statement that calls a function of the file whose result must be used, or
//! that builds a sequence and leaves it.

use super::TreeCheck;
use super::discard::is_discarded;
use super::names::FileNames;
use super::node::{callee, code, first, initializer, last, qualified, unwrapped};
use super::types;
use crate::config::Config;
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// The operations of a sequence that give another one.
const INTERMEDIATE: [&str; 18] = [
    "map",
    "mapIndexed",
    "mapNotNull",
    "filter",
    "filterNot",
    "filterNotNull",
    "flatMap",
    "take",
    "takeWhile",
    "drop",
    "dropWhile",
    "distinct",
    "distinctBy",
    "sorted",
    "sortedBy",
    "onEach",
    "withIndex",
    "chunked",
];

/// What the library's `asSequence` is called on.
const ITERABLES: [&str; 14] = [
    "String",
    "CharSequence",
    "List",
    "Set",
    "Map",
    "MutableList",
    "MutableSet",
    "MutableMap",
    "Collection",
    "Iterable",
    "Array",
    "IntArray",
    "ArrayList",
    "HashSet",
];

pub(super) struct IgnoredReturnValue {
    /// The bare names of the annotations that say a result must be used.
    annotations: Vec<String>,
    /// The bare names of the functions the config lets be ignored.
    ignored: Vec<String>,
}

impl IgnoredReturnValue {
    pub(super) fn new(config: &Config) -> Self {
        let rule = config.detekt.rule("IgnoredReturnValue");
        let bare = |key: &str| -> Vec<String> {
            rule.as_ref()
                .map_or_else(Vec::new, |found| found.strings(key))
                .into_iter()
                .map(|name| name.rsplit('.').next().unwrap_or(name).to_owned())
                .collect()
        };
        let mut annotations = bare("returnValueAnnotations");
        if annotations.is_empty() {
            annotations = vec!["CheckResult".to_owned(), "CheckReturnValue".to_owned()];
        }
        Self {
            annotations,
            ignored: bare("ignoreFunctionCall"),
        }
    }

    /// Whether the declaration of a function says its result matters.
    fn is_checked<'t>(&self, names: &FileNames<'t>, function: Psi<'t>) -> bool {
        let is_excused = std::iter::once(function)
            .chain(function.ancestors())
            .any(|owner| annotations(owner).any(|name| name == "CanIgnoreReturnValue"));
        if is_excused {
            return false;
        }
        // Only an annotation the file declares is sure to resolve
        let is_annotated = annotations(function).any(|name| {
            self.annotations.iter().any(|wanted| wanted == name) && names.classes.contains_key(name)
        });
        let returned = function
            .children()
            .skip_while(|child| child.kind() != Kind::Colon)
            .find(|child| child.kind() == Kind::TypeReference);
        let is_lazy = match returned {
            Some(reference) => {
                types::written(names, reference).is_some_and(|found| found.name == "Sequence")
            }
            None => initializer(function).is_some_and(|body| is_sequence(names, body)),
        };
        is_annotated || is_lazy
    }

    /// Whether `call`, a plain `name(...)` or `this.name(...)`, reaches a function of the file that
    /// is checked.
    fn calls_checked<'t>(&self, names: &FileNames<'t>, call: Psi<'t>, name: &str) -> bool {
        let Some(functions) = names.functions.get(name) else {
            return false;
        };
        let is_all_checked = functions.iter().all(|function| {
            function.child(Kind::Dot).is_none() && self.is_checked(names, *function)
        });
        is_all_checked && !names.values.contains(name) && is_reached(functions, call)
    }
}

/// The names of the annotations of a declaration.
fn annotations(declaration: Psi<'_>) -> impl Iterator<Item = &str> {
    declaration
        .child(Kind::ModifierList)
        .into_iter()
        .flat_map(code)
        .filter(|entry| entry.kind() == Kind::AnnotationEntry)
        .filter_map(|entry| entry.text().trim_start_matches('@').split('(').next())
        .map(str::trim)
}

/// Whether the call surely means one of `functions`: no receiver on the way out can take the name.
fn is_reached(functions: &[Psi<'_>], call: Psi<'_>) -> bool {
    for scope in call.ancestors() {
        match scope.kind() {
            Kind::FunctionLiteral | Kind::ObjectLiteral => return false,
            Kind::Fun if scope.child(Kind::Dot).is_some() => return false,
            Kind::Class | Kind::ObjectDeclaration => {
                let is_member = scope.child(Kind::ClassBody).is_some_and(|body| {
                    functions
                        .iter()
                        .any(|function| function.parent() == Some(body))
                });
                if is_member {
                    return true;
                }
                if scope.child(Kind::SuperTypeList).is_some() {
                    return false;
                }
            }
            _ => {}
        }
    }
    functions.iter().any(|function| function.is_in(Kind::File))
}

/// Whether an expression surely gives a `Sequence`.
fn is_sequence<'t>(names: &FileNames<'t>, expression: Psi<'t>) -> bool {
    let node = unwrapped(expression);
    if let Some(name) = callee(node) {
        let is_builder = matches!(name, "sequenceOf" | "generateSequence" | "emptySequence");
        return is_builder && names.is_library(name);
    }
    let Some((receiver, selector)) = qualified(node) else {
        return false;
    };
    let Some(name) = callee(selector).filter(|name| names.is_library(name)) else {
        return false;
    };
    if name == "asSequence" {
        return types::inferred(names, receiver)
            .is_some_and(|found| ITERABLES.contains(&found.name) && !found.is_nullable);
    }
    INTERMEDIATE.contains(&name) && is_sequence(names, receiver)
}

impl TreeCheck for IgnoredReturnValue {
    const NAME: &'static str = "IgnoredReturnValue";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for node in tree.all(Kind::CallExpression) {
            // The statement is the call itself, or the qualified expression it ends
            let statement = node
                .parent()
                .filter(|parent| qualified(*parent).is_some() && last(*parent) == Some(node))
                .unwrap_or(node);
            if !is_discarded(statement) {
                continue;
            }
            let Some(name) = callee(node) else {
                continue;
            };
            if self.ignored.iter().any(|ignored| ignored == name) {
                continue;
            }
            let names = names.get_or_insert_with(|| FileNames::read(tree));
            let is_plain = statement == node
                || first(statement).is_some_and(|receiver| receiver.text() == "this");
            let is_ignored = is_sequence(names, statement)
                || (is_plain && self.calls_checked(names, node, name));
            if is_ignored {
                report.report_at(
                    first(node).map_or(node.start(), Psi::start),
                    format!("The call {name} is returning a value that is ignored."),
                );
            }
        }
    }
}
