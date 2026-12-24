//! `string-template-indent`: the lines of a raw string followed by `trimIndent()`.

use crate::rules::Report;

use super::super::walk::{
    indent_step, is_followed_by, is_multiline_template, is_string_line_break, line_indent,
};
use crate::rules::psi::{Kind, Psi, Tree};

const RAW_QUOTES: &str = "\"\"\"";
const TRIM_INDENT: [&str; 1] = ["trimIndent()"];

/// The rule `string-template-indent`.
pub(in super::super) fn check(tree: &Tree, report: &mut Report<'_>) {
    let step = indent_step(report.config());
    for template in tree.all(Kind::StringTemplate) {
        if !is_multiline_template(template) || !is_followed_by(template, &TRIM_INDENT) {
            continue;
        }
        if !template.starts_line() && !may_start_on_line(template) {
            report.report_at(
                template.start(),
                "Expected newline before multiline string template",
            );
        }
        check_after(template, report);
        if has_mixed_indent(template) {
            report.report_at(
                template.start(),
                "Indentation of multiline raw string literal should not contain both tab(s) and space(s)",
            );
            continue;
        }
        let indent = line_indent(template);
        let expected = if template.starts_line() {
            indent.to_owned()
        } else {
            format!("{indent}{step}")
        };
        check_lines(template, &expected, report);
    }
}

fn may_start_on_line(template: Psi<'_>) -> bool {
    let Some(before) = template.prev_code_leaf() else {
        return false;
    };
    let is_after_wrapped_parameters = || {
        before
            .prev_code_leaf()
            .is_some_and(|leaf| leaf.kind() == Kind::RPar && leaf.starts_line())
    };
    let is_body = before.kind() == Kind::Assign && before.is_in(Kind::Fun);
    before.kind() == Kind::ReturnKeyword || (is_body && is_after_wrapped_parameters())
}

fn check_after(template: Psi<'_>, report: &mut Report<'_>) {
    let Some(next) = template.parent().and_then(Psi::next_leaf) else {
        return;
    };
    let is_before_operator = next.is_in(Kind::BinaryExpression)
        && next
            .next()
            .is_some_and(|sibling| sibling.kind() == Kind::OperationReference);
    let may_follow = next.is_newline_space()
        || next.kind() == Kind::Comma
        || next.is_in(Kind::DotQualifiedExpression)
        || is_before_operator;
    if !may_follow {
        report.report_at(
            next.start(),
            "Expected newline after multiline string template",
        );
    }
}

/// How many characters of white space `line` starts with.
fn indent_length(line: &str) -> usize {
    line.chars()
        .take_while(|letter| letter.is_whitespace())
        .count()
}

/// The first `length` characters of white space of `line`, or as many as it has.
fn indent_of(line: &str, length: usize) -> &str {
    let end = line
        .char_indices()
        .take_while(|(_, letter)| letter.is_whitespace())
        .take(length)
        .last()
        .map_or(0, |(index, letter)| index + letter.len_utf8());
    line.get(..end).unwrap_or_default()
}

fn has_text(line: &str) -> bool {
    !line.trim().is_empty()
}

fn has_mixed_indent(template: Psi<'_>) -> bool {
    let lines = || {
        template
            .text()
            .split('\n')
            .map(|line| line.strip_prefix(RAW_QUOTES).unwrap_or(line))
            .map(|line| line.strip_suffix(RAW_QUOTES).unwrap_or(line))
            .filter(|line| has_text(line))
    };
    let shared = lines().map(indent_length).min().unwrap_or(0);
    let mut letters = lines().flat_map(|line| indent_of(line, shared).chars());
    let first = letters.next();
    letters.any(|letter| Some(letter) != first)
}

/// How far all lines after the opening quotes are indented.
fn shared_indent(template: Psi<'_>) -> usize {
    template
        .text()
        .split('\n')
        .filter(|line| !line.starts_with(RAW_QUOTES))
        .map(|line| line.strip_suffix(RAW_QUOTES).unwrap_or(line))
        .filter(|line| has_text(line))
        .map(indent_length)
        .min()
        .unwrap_or(0)
}

fn check_lines(template: Psi<'_>, expected: &str, report: &mut Report<'_>) {
    let shared = shared_indent(template);
    let after_opening = template
        .child(Kind::OpenQuote)
        .and_then(Psi::next_leaf)
        .filter(|leaf| has_text(leaf.text()));
    if let Some(leaf) = after_opening {
        report.report_at(
            leaf.end(),
            "Missing newline after the opening quotes of the raw string literal",
        );
    }
    for entry in template.children() {
        let starts_line = entry.prev_leaf().is_some_and(is_string_line_break);
        let is_content = entry.kind() != Kind::OpenQuote && !is_string_line_break(entry);
        if is_content && starts_line {
            check_entry(entry, shared, expected, report);
        }
    }
    let before_closing = template
        .last_child()
        .and_then(Psi::prev_leaf)
        .filter(|leaf| has_text(leaf.text()));
    if let Some(leaf) = before_closing {
        report.report_at(
            leaf.end(),
            "Missing newline before the closing quotes of the raw string literal",
        );
    }
}

/// Checks the indent of `entry`, the first on its line; `shared` is how far all lines are indented.
fn check_entry(entry: Psi<'_>, shared: usize, expected: &str, report: &mut Report<'_>) {
    let is_before_closing = !has_text(entry.text())
        && entry
            .next_code()
            .is_some_and(|sibling| sibling.kind() == Kind::ClosingQuote);
    let current = if is_before_closing {
        entry.text()
    } else {
        indent_of(entry.text(), shared)
    };
    let expected = if is_before_closing || shared > 0 {
        expected
    } else {
        ""
    };
    let is_tab_indented = report.config().editorconfig.get("indent_style") == Some("tab");
    let (wrong, wrong_name) = if is_tab_indented {
        (' ', "space")
    } else {
        ('\t', "tab")
    };
    if let Some(index) = current.find(wrong) {
        report.report_at(
            entry.start() + index,
            format!("Unexpected '{wrong_name}' character(s) in margin of multiline string"),
        );
    } else if current != expected {
        report.report_at(
            entry.start() + current.len(),
            "Unexpected indent of raw string literal",
        );
    }
}
