//! Detekt's remaining coroutine, naming and performance rules, read from the compiler-shaped tree.
//! `SleepInsteadOfDelay` is not here: detekt cannot resolve `Thread` in the lint gate's run, so it never fires.

mod arrays;
mod dispatcher;
mod implicit_it;
mod member_name;
mod package;
mod ranges;
mod shadowing;
mod spread;
mod syntax;
mod temporary;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    vec![
        Box::new(dispatcher::InjectDispatcher::new(config)),
        Box::new(package::InvalidPackageDeclaration::new(config)),
        Box::new(member_name::MemberNameEqualsClassName::new(config)),
        Box::new(shadowing::NoNameShadowing),
        Box::new(arrays::ArrayPrimitive),
        Box::new(ranges::ForEachOnRange),
        Box::new(spread::SpreadOperator),
        Box::new(temporary::UnnecessaryTemporaryInstantiation),
    ]
}
