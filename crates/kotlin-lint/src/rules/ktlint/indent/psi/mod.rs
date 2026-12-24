//! A Kotlin syntax tree of the shape the Kotlin compiler builds, which is what ktlint's indentation is defined on.
//!
//! The `tree-sitter` tree names and nests things differently and misreads some code; an indent depends on the exact
//! element a line break sits in, so this follows the compiler's own lexer and parser (`KotlinParsing`,
//! `KotlinExpressionParsing`). A file they would report an error for gives no tree, as ktlint gives no findings for it.

mod kind;
mod layout;
mod lexer;
mod parser;
mod token_text;
mod tree;

pub(super) use kind::Kind;
pub(super) use tree::{NodeId, Tree};

/// The tree of `text`, or `None` when it is not valid Kotlin; `is_script` reads it as a `.kts` file.
pub(super) fn parse(text: &str, is_script: bool) -> Option<Tree<'_>> {
    let tokens = lexer::tokens(text);
    let file = parser::parse(text, &tokens, is_script)?;
    Some(layout::build(text, &tokens, &file))
}
