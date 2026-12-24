//! `UnsafeCast`: a cast the compiler knows cannot succeed, between two types the file fully describes.

use super::TreeCheck;
use super::names::FileNames;
use super::node::{code, first, last, name_of, operator};
use super::types::{self, NOTHING, SCALARS, Type};
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

/// How long a chain of superclasses is followed.
const MAX_DEPTH: usize = 16;

const COLLECTIONS: [&str; 6] = [
    "List",
    "Set",
    "Map",
    "MutableList",
    "MutableSet",
    "MutableMap",
];

pub(super) struct UnsafeCast;

impl TreeCheck for UnsafeCast {
    const NAME: &'static str = "UnsafeCast";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for node in tree.all(Kind::BinaryWithType) {
            let is_safe = match operator(node) {
                Some(Kind::AsKeyword) => false,
                Some(Kind::AsSafe) => true,
                _ => continue,
            };
            let names = names.get_or_insert_with(|| FileNames::read(tree));
            let (Some(value), Some(target)) = (first(node), last(node)) else {
                continue;
            };
            let types = types::inferred(names, value).zip(types::written(names, target));
            if types.is_some_and(|(from, to)| never_succeeds(names, from, to, is_safe)) {
                report.report_at(
                    node.start(),
                    format!(
                        "{} cast to {} cannot succeed.",
                        value.text(),
                        target.text().trim_end_matches('?')
                    ),
                );
            }
        }
    }
}

fn never_succeeds(names: &FileNames<'_>, from: Type<'_>, to: Type<'_>, is_safe: bool) -> bool {
    if from.name == NOTHING {
        return !is_safe && !to.is_nullable;
    }
    // `null` passes from one nullable type to another
    if to.is_nullable || from.name == to.name {
        return false;
    }
    if SCALARS.contains(&from.name) {
        return SCALARS.contains(&to.name) || COLLECTIONS.contains(&to.name);
    }
    superclasses(names, from.name)
        .zip(superclasses(names, to.name))
        .is_some_and(|(above_from, above_to)| {
            !above_from.contains(&to.name) && !above_to.contains(&from.name)
        })
}

/// The class `name` and every class above it, when it is a class and the file declares them all.
fn superclasses<'t>(names: &FileNames<'t>, name: &str) -> Option<Vec<&'t str>> {
    // A nested class's bare name may mean another class elsewhere in the file
    let mut class = (*names.classes.get(name)?).filter(|found| found.is_in(Kind::File))?;
    let mut found = vec![name_of(class)?];
    for _ in 0..MAX_DEPTH {
        class.child(Kind::ClassKeyword)?;
        match parent_of(names, class)? {
            Parent::Root => return Some(found),
            Parent::Class(parent) => class = parent,
        }
        found.push(name_of(class)?);
    }
    None
}

/// What a class extends, when the file can tell.
enum Parent<'t> {
    /// Nothing but `Any` and interfaces.
    Root,
    Class(Psi<'t>),
}

fn parent_of<'t>(names: &FileNames<'t>, class: Psi<'t>) -> Option<Parent<'t>> {
    let mut parent = Parent::Root;
    let entries = class.child(Kind::SuperTypeList).into_iter().flat_map(code);
    for entry in entries.filter(|entry| entry.kind() != Kind::Comma) {
        let spelled = entry.text().split(['(', '<', ' ']).next()?;
        let declared = (*names.classes.get(spelled)?)?;
        if declared.child(Kind::ClassKeyword).is_some() {
            parent = Parent::Class(declared);
        } else {
            declared.child(Kind::InterfaceKeyword)?;
        }
    }
    Some(parent)
}
