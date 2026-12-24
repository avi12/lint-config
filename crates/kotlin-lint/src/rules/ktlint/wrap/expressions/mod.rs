//! Rules about line breaks inside calls, chains, operators and strings.

mod arguments;
mod binary;
mod chains;
mod lambdas;
mod multiline;
mod operators;
mod strings;

pub(super) use arguments::check as check_arguments;
pub(super) use binary::check as check_binary;
pub(super) use chains::check as check_chains;
pub(super) use lambdas::check as check_lambdas;
pub(super) use multiline::check as check_multiline;
pub(super) use operators::{check_assignments, check_mixed_conditions, check_operators};
pub(super) use strings::check as check_strings;
