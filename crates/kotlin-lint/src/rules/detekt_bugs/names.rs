//! What a file declares and imports, which decides whether a familiar name still means the library's.

use std::collections::{HashMap, HashSet};

use super::node::name_of;
use crate::rules::psi::{Kind, Psi, Tree};

/// The names one file gives a meaning of its own.
#[derive(Default)]
pub(super) struct FileNames<'t> {
    /// The classes, interfaces and objects by name; `None` when two share one.
    pub(super) classes: HashMap<&'t str, Option<Psi<'t>>>,
    /// The functions by name.
    pub(super) functions: HashMap<&'t str, Vec<Psi<'t>>>,
    /// Properties and parameters.
    pub(super) values: HashSet<&'t str>,
    /// Type aliases, type parameters, imports and their aliases.
    pub(super) other: HashSet<&'t str>,
}

impl<'t> FileNames<'t> {
    pub(super) fn read(tree: &'t Tree) -> Self {
        let mut names = Self::default();
        for node in tree.nodes() {
            match node.kind() {
                Kind::Class | Kind::ObjectDeclaration => {
                    if let Some(name) = name_of(node) {
                        names
                            .classes
                            .entry(name)
                            .and_modify(|found| *found = None)
                            .or_insert(Some(node));
                    }
                }
                Kind::Fun => {
                    if let Some(name) = name_of(node) {
                        names.functions.entry(name).or_default().push(node);
                    }
                }
                Kind::Property | Kind::ValueParameter => names.values.extend(name_of(node)),
                Kind::TypeAlias | Kind::TypeParameter => names.other.extend(name_of(node)),
                Kind::ImportDirective => names.other.extend(imported(node.text())),
                _ => {}
            }
        }
        names
    }

    /// Whether `name`, written bare, can only mean what the standard library calls so.
    pub(super) fn is_library(&self, name: &str) -> bool {
        !self.classes.contains_key(name)
            && !self.functions.contains_key(name)
            && !self.values.contains(name)
            && !self.other.contains(name)
    }
}

/// The name an import brings in, unless it is the standard library's own.
fn imported(directive: &str) -> Option<&str> {
    let path = directive
        .strip_prefix("import")?
        .trim()
        .trim_end_matches(';');
    if let Some((_, alias)) = path.split_once(" as ") {
        return Some(alias.trim());
    }
    // `java.util` holds the classes the library's collection aliases stand for
    let is_same_meaning = path.starts_with("kotlin.") || path.starts_with("java.util.");
    if is_same_meaning {
        return None;
    }
    path.rsplit('.').next()
}
