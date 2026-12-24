//! Calls with a shorter equivalent: `UseCheckNotNull`, `UseRequireNotNull` and
//! `UseAnyOrNoneInsteadOfFind`.

use super::syntax::{Call, argument_value, each_sound_node, null_comparison};
use super::types::{Kind, infer, is_extended, is_shadowed};
use crate::finding::Tool;
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

/// The rules of this module.
pub(super) fn rules() -> [Box<dyn Rule>; 3] {
    [
        Box::new(NotNullCheck::Check),
        Box::new(NotNullCheck::Require),
        Box::new(UseAnyOrNone),
    ]
}

/// `check(x != null)` and `require(x != null)`.
#[derive(Clone, Copy)]
enum NotNullCheck {
    Check,
    Require,
}

impl NotNullCheck {
    fn function(self) -> &'static str {
        match self {
            Self::Check => "check",
            Self::Require => "require",
        }
    }
}

impl Rule for NotNullCheck {
    fn id(&self) -> &'static str {
        match self {
            Self::Check => "UseCheckNotNull",
            Self::Require => "UseRequireNotNull",
        }
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let function = self.function();
        each_sound_node(file, &mut |node| {
            let Some(call) = Call::read(file, node) else {
                return;
            };
            // The inner call of `check(..) { }` is read again as part of the outer one
            let is_inner = node.parent().is_some_and(|parent| {
                Call::read(file, parent).is_some_and(|outer| outer.callee == call.callee)
            });
            let is_library = call
                .receiver
                .is_none_or(|receiver| file.text_of(receiver) == "kotlin");
            if is_inner || !is_library || file.text_of(call.callee) != function {
                return;
            }
            let is_not_null = call
                .arguments
                .first()
                .and_then(|first| argument_value(*first))
                .and_then(|value| null_comparison(file, value))
                .is_some_and(|(_, operator)| operator == "!=");
            if is_not_null && !is_shadowed(file, function) {
                report.report_at(
                    call.callee.start_byte(),
                    format!(
                        "Use {function}NotNull() instead of {function}() for checking not-null."
                    ),
                );
            }
        });
    }
}

struct UseAnyOrNone;

impl Rule for UseAnyOrNone {
    fn id(&self) -> &'static str {
        "UseAnyOrNoneInsteadOfFind"
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        each_sound_node(file, &mut |node| {
            let Some((value, operator)) = null_comparison(file, node) else {
                return;
            };
            let Some(call) = Call::read(file, value) else {
                return;
            };
            let name = file.text_of(call.callee);
            let is_search = matches!(name, "find" | "firstOrNull" | "lastOrNull");
            let is_library = call
                .receiver
                .and_then(|receiver| infer(file, receiver))
                .is_some_and(|typed| {
                    !matches!(typed.kind, Kind::Map | Kind::MutableMap | Kind::Primitive)
                });
            if !is_search || !is_library || is_extended(file, name) {
                return;
            }
            let better = if operator == "!=" { "any" } else { "none" };
            report.report_at(
                call.callee.start_byte(),
                format!("Use '{better}' instead of '{name}'"),
            );
        });
    }
}
