//! The closing quotes of a raw string that is trimmed: they stand where the string starts.

use super::Findings;
use super::psi::{Kind, NodeId, Tree};

const TRIMMING_CALLS: [&str; 2] = ["trimIndent()", "trimMargin()"];
const RAW_QUOTE: &str = "\"\"\"";
const MIXED: &str = "Indentation of multiline string should not contain both tab(s) and space(s)";
const MISPLACED: &str = "Unexpected indent of multiline string closing quotes";

/// What the place of the quotes is measured from.
#[derive(Clone, Copy)]
pub(super) struct Indents {
    /// The indent in force where the string is.
    pub(super) current: usize,
    /// One indent.
    pub(super) size: usize,
}

/// Checks the string `template`, whose last part is only text.
pub(super) fn check(tree: &Tree<'_>, template: NodeId, indents: Indents, found: &mut Findings) {
    let is_trimmed = tree
        .siblings_after(template)
        .find(|sibling| tree.kind(*sibling) != Kind::Dot)
        .is_some_and(|call| {
            tree.kind(call) == Kind::CallExpression && TRIMMING_CALLS.contains(&tree.text(call))
        });
    let is_multiline = is_trimmed
        && tree
            .children(template)
            .any(|part| tree.kind(part) == Kind::LiteralEntry && is_line_break(tree.text(part)));
    if !is_multiline {
        return;
    }
    if has_mixed_indents(tree.text(template)) {
        found.push((tree.start(template), MIXED.to_owned()));
        return;
    }
    let expected = expected_indent(tree, template, indents);
    for part in tree
        .children(template)
        .filter(|part| is_line_end(tree, *part))
    {
        let text = tree.text(part);
        let indent = if is_line_break(text) {
            ""
        } else {
            leading_space(text)
        };
        let is_placed = indent.len() == expected && indent.bytes().all(|byte| byte == b' ');
        if !is_placed {
            found.push((tree.start(part), MISPLACED.to_owned()));
        }
    }
}

/// Whether `part` is the closing quotes or the white space before them, at the start of a line.
fn is_line_end(tree: &Tree<'_>, part: NodeId) -> bool {
    let is_before_quotes = || {
        tree.text(part).trim().is_empty()
            && tree
                .next_code_sibling(part)
                .is_some_and(|next| tree.kind(next) == Kind::CloseQuote)
    };
    let is_end = tree.kind(part) == Kind::CloseQuote || is_before_quotes();
    is_end
        && tree
            .previous_leaf(part)
            .is_some_and(|before| is_line_break(tree.text(before)))
}

fn is_line_break(text: &str) -> bool {
    matches!(text, "\n" | "\r\n")
}

fn leading_space(text: &str) -> &str {
    let length = text.len() - text.trim_start().len();
    text.get(..length).unwrap_or_default()
}

fn expected_indent(tree: &Tree<'_>, template: NodeId, indents: Indents) -> usize {
    let space = tree
        .previous_leaf(template)
        .filter(|leaf| tree.kind(*leaf) == Kind::Space)
        .map(|space| tree.text(space));
    let code = tree.previous_code_leaf(template);
    let code_kind = code.map(|leaf| tree.kind(leaf));
    let is_function_body = code_kind == Some(Kind::Assign)
        && code.is_some_and(|leaf| tree.parent_kind(leaf) == Kind::Fun)
        && space.is_none_or(|space| space == " ");
    if code_kind == Some(Kind::ReturnWord) || is_function_body {
        return tree.line_indent(template) + indents.size;
    }
    if space.is_some_and(is_line_break) {
        return 0;
    }
    indents.current
}

/// Whether the lines of the string share an indent of both tabs and spaces.
fn has_mixed_indents(text: &str) -> bool {
    let lines = || {
        text.lines().filter(|line| {
            let is_edge = line.starts_with(RAW_QUOTE) || line.ends_with(RAW_QUOTE);
            !is_edge && !line.trim().is_empty()
        })
    };
    let shared = lines()
        .map(|line| leading_space(line).chars().count())
        .min()
        .unwrap_or(0);
    let mut symbols = lines().flat_map(|line| line.chars().take(shared));
    let first = symbols.next();
    symbols.any(|symbol| Some(symbol) != first)
}
