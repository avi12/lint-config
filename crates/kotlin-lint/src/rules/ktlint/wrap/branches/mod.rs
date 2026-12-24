//! Rules about the branches of an `if` and the bodies of a loop.

mod braces;
mod layout;

pub(super) use braces::{check_else, check_if_braces, check_loops, check_multiline_if};
pub(super) use layout::check as check_layout;
