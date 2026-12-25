//! The detekt rules that need types, done from one file's syntax.
//!
//! The lint gate runs detekt with a classpath, so these rules do fire there. Each version here looks
//! only at what the file says and stays quiet when that does not decide it: a miss is possible, a
//! finding detekt would not make is a bug. See `APPROX.md` for what each one misses and which are left
//! to the compiler.

mod annotations;
mod boolean_name;
mod names;
mod nullness;
mod parameter;
mod private_member;
mod private_property;
mod references;
mod scan;
mod suspending;
mod unnecessary_let;
mod var_could_be_val;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(private_member::UnusedPrivateMember::new(config)),
        Box::new(private_property::UnusedPrivateProperty::new(config)),
        Box::new(parameter::UnusedParameter::new(config)),
        Box::new(annotations::ForbiddenAnnotation::new(config)),
        Box::new(boolean_name::BooleanPropertyNaming::new(config)),
        Box::new(nullness::UnsafeCallOnNullableType),
        Box::new(suspending::RedundantSuspendModifier),
        Box::new(suspending::SuspendFunWithFlowReturnType),
        Box::new(unnecessary_let::UnnecessaryLet),
        Box::new(var_could_be_val::VarCouldBeVal),
    ]
}
