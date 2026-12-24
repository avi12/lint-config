//! The style family against small files: what each rule flags and what detekt lets pass.

mod support;

use support::{config_with_detekt, lint_at, lint_text, lint_with, rule_names};

const PRESET: &str = "\
style:
  BracesOnIfStatements:
    active: true
    singleLine: always
    multiLine: always
  BracesOnWhenStatements:
    active: true
    singleLine: necessary
    multiLine: consistent
  MandatoryBracesLoops:
    active: true
";

/// The `rule:line:column` of what the style rules find in `text`, ignoring other families.
fn found(text: &str, rule: &str) -> Vec<String> {
    lint_with(text, &config_with_detekt(PRESET))
        .iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| format!("{}:{}", finding.line, finding.column))
        .collect()
}

#[test]
fn if_without_braces_is_flagged_at_if_and_else() {
    let text = "fun f(b: Boolean) {\n  if (b) g() else h()\n  if (b) {\n    g()\n  } else if (b) {\n    h()\n  }\n}\n";
    assert_eq!(found(text, "BracesOnIfStatements"), ["2:3", "2:14"]);
}

#[test]
fn when_branches_follow_the_consistent_and_necessary_policies() {
    let extra = "fun f(a: Int) {\n  when (a) {\n    1 -> { g() }\n    else -> h()\n  }\n}\n";
    assert_eq!(found(extra, "BracesOnWhenStatements"), ["3:7"]);
    let mixed = "fun f(a: Int) {\n  when (a) {\n    1 -> {\n      g()\n      h()\n    }\n    else -> h()\n  }\n}\n";
    assert_eq!(found(mixed, "BracesOnWhenStatements"), ["2:3"]);
    let fine = "fun f(a: Int) {\n  when (a) { 1 -> g() else -> { g(); h() } }\n}\n";
    assert_eq!(found(fine, "BracesOnWhenStatements"), Vec::<String>::new());
}

#[test]
fn a_multi_line_loop_needs_braces_even_though_the_grammar_splits_the_body_off() {
    let text = "fun f(b: Boolean) {\n  while (b)\n    g()\n  for (i in 1..3) g()\n  do\n    g()\n  while (b)\n}\n";
    assert_eq!(found(text, "MandatoryBracesLoops"), ["3:5", "6:5"]);
}

#[test]
fn a_rule_the_config_does_not_list_stays_off() {
    let text = "fun f(b: Boolean) {\n  if (b) g()\n}\n";
    assert_eq!(lint_at("A.kt", text, &config_with_detekt("")).len(), 0);
}

#[test]
fn without_a_config_the_default_active_rules_still_run() {
    assert_eq!(lint_text("package a\n\nclass A\n"), []);
    assert_eq!(rule_names("package a\n\nclass A\n"), Vec::<&str>::new());
}
