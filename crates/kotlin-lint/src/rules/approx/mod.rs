//! The detekt rules that normally need type information, done from one file's syntax.
//!
//! detekt run without a classpath (as the preset runs it) skips the type-bound rules, so
//! `CanBeNonNullable`, `RedundantSuspendModifier`, `SuspendFunWithFlowReturnType`,
//! `UnnecessaryLet`, `UnsafeCallOnNullableType` and `UnsafeCast` report nothing and are not
//! built here. The three `Unused*` rules need only same-file facts, and each reports a name
//! only when it occurs nowhere else in its scope, so a miss is possible and a false finding is
//! not. See `APPROX.md`.

mod names;
mod parameter;
mod private_member;
mod private_property;
mod scan;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(private_member::UnusedPrivateMember),
        Box::new(private_property::UnusedPrivateProperty::new(config)),
        Box::new(parameter::UnusedParameter::new(config)),
    ]
}
