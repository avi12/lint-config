//! What the spacing rules read: every token of a file, and the part each one plays.
//!
//! ktlint judges a space by the leaves around it and by the node they belong to. This is that much of a parse and no
//! more: a lossless token list, bracket pairs, and the role of each bracket and colon.

mod angles;
mod cache;
mod classes;
mod declarations;
mod functions;
mod lambdas;
mod lexer;
mod modifiers;
mod outline;
mod roles;
mod strings;
mod token;
mod types;

pub(super) use cache::with_outline;
pub(super) use modifiers::{ModifierList, ModifierPart};
pub(super) use outline::{Outline, ParameterList};
pub(super) use roles::{BlockOwner, Role, TypeParameterOwner};
pub(super) use token::Kind;
