//! `ReturnFromFinally`: a `return` that leaves a `finally` block, which drops the exception on its way.

use super::TreeCheck;
use super::node::{callee, name_of};
use crate::config::Config;
use crate::rules::Report;
use crate::rules::psi::{Kind, Psi, Tree};

pub(super) struct ReturnFromFinally {
    is_ignoring_labeled: bool,
}

impl ReturnFromFinally {
    pub(super) fn new(config: &Config) -> Self {
        let is_ignoring_labeled = config
            .detekt
            .rule("ReturnFromFinally")
            .is_some_and(|rule| rule.bool("ignoreLabeled", false));
        Self {
            is_ignoring_labeled,
        }
    }
}

impl TreeCheck for ReturnFromFinally {
    const NAME: &'static str = "ReturnFromFinally";

    fn check_tree(&self, tree: &Tree, report: &mut Report<'_>) {
        for jump in tree.all(Kind::Return) {
            let label = jump
                .child(Kind::LabelQualifier)
                .and_then(|qualifier| qualifier.child(Kind::Label))
                .and_then(name_of);
            if label.is_some() && self.is_ignoring_labeled {
                continue;
            }
            for above in jump.ancestors() {
                // Past a function, or what its own label names, the jump stays inside
                let is_target = label.is_some_and(|wanted| is_labelled(above, wanted));
                if above.kind() == Kind::Fun || is_target {
                    break;
                }
                // A return inside two finally blocks is reported for each
                if above.kind() == Kind::Finally {
                    report.report_at(
                        jump.start(),
                        "Do not return within a finally statement. This can discard exceptions.",
                    );
                }
            }
        }
    }
}

/// Whether `node` is what `return@wanted` returns from.
fn is_labelled(node: Psi<'_>, wanted: &str) -> bool {
    match node.kind() {
        Kind::LabeledExpression => {
            node.child(Kind::LabelQualifier)
                .and_then(|qualifier| qualifier.child(Kind::Label))
                .and_then(name_of)
                == Some(wanted)
        }
        // A lambda handed to a call is labelled by the function's name
        Kind::CallExpression => callee(node) == Some(wanted),
        _ => false,
    }
}
