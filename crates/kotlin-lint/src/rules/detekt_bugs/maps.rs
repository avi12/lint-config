//! `MapGetWithNotNullAssertionOperator`: `map[key]!!` and `map.get(key)!!` on a value typed `Map`. A
//! `MutableMap` has a `get` of its own, which detekt does not match.

use super::TreeCheck;
use super::names::FileNames;
use super::node::{arguments, callee, first, operator, qualified, unwrapped};
use super::types;
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

pub(super) struct MapGetWithNotNullAssertionOperator;

impl TreeCheck for MapGetWithNotNullAssertionOperator {
    const NAME: &'static str = "MapGetWithNotNullAssertionOperator";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        let mut names = None;
        for node in tree.all(Kind::PostfixExpression) {
            if operator(node) != Some(Kind::ExclExcl) {
                continue;
            }
            let map = first(node).and_then(|operand| receiver_of_get(unwrapped(operand)));
            let Some(map) = map else {
                continue;
            };
            let names = names.get_or_insert_with(|| FileNames::read(tree));
            if types::inferred(names, map).is_some_and(|found| found.name == "Map") {
                report.report_at(
                    node.start(),
                    "map.get() with not-null assertion operator (!!)",
                );
            }
        }
    }
}

/// The receiver of `receiver[key]` or `receiver.get(key)`.
fn receiver_of_get(node: Psi<'_>) -> Option<Psi<'_>> {
    if node.kind() == Kind::ArrayAccessExpression {
        let is_one_key = node
            .child(Kind::Indices)
            .is_some_and(|indices| indices.child(Kind::Comma).is_none());
        return first(node).filter(|_| is_one_key);
    }
    let (receiver, selector) = qualified(node)?;
    let is_get = callee(selector) == Some("get") && arguments(selector) == 1;
    is_get.then_some(receiver)
}
