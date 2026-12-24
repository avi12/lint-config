//! Detekt's style, comments, empty-blocks, exceptions and potential-bugs rules that read syntax.

mod braces;
mod calls;
mod catching;
mod classes;
mod constants;
mod docs;
mod empty;
mod file;
mod forbidden;
mod iterators;
mod magic;
mod modifiers;
pub(super) mod pattern;
mod potential;
pub(super) mod shared;
mod throwing;

use crate::config::Config;
use crate::rules::Rule;

/// The rules of this family under `config`.
pub(super) fn rules(config: &Config) -> Vec<Box<dyn Rule>> {
    let when_setting = |key: &str, default: &str| {
        config.detekt.rule("BracesOnWhenStatements").map_or_else(
            || braces::WhenPolicy::parse(default),
            |rule| braces::WhenPolicy::parse(rule.string(key, default)),
        )
    };
    let if_rule = config.detekt.rule("BracesOnIfStatements");
    let is_always = |key: &str| {
        if_rule
            .as_ref()
            .is_some_and(|rule| rule.string(key, "") == "always")
    };
    let mut all: Vec<Box<dyn Rule>> = vec![
        Box::new(braces::BracesOnIfStatements {
            is_always: is_always("singleLine") && is_always("multiLine"),
        }),
        Box::new(braces::BracesOnWhenStatements {
            single_line: when_setting("singleLine", "necessary"),
            multi_line: when_setting("multiLine", "consistent"),
        }),
        Box::new(braces::MandatoryBracesLoops),
        Box::new(magic::MagicNumber::new(config)),
        Box::new(forbidden::ForbiddenComment::new(config)),
        Box::new(potential::LateinitUsage::new(config)),
        Box::new(docs::UndocumentedPublicClass::new(config)),
        Box::new(docs::UndocumentedPublicFunction::new(config)),
    ];
    all.extend(empty::rules(config));
    all.extend(catching::rules(config));
    all.extend(throwing::rules(config));
    all.extend(calls::rules(config));
    all.extend(file::rules(config));
    all.extend(modifiers::rules());
    all.extend(classes::rules());
    all.extend(iterators::rules());
    all.extend(constants::rules(config));
    all
}
