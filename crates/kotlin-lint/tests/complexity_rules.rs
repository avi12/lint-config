//! The complexity rules against small files, with thresholds low enough to reach.

mod support;

use support::{config_with_detekt, lint_text, lint_with, rule_names};

/// The findings of `rule` on `text` as `line:column: message` under the detekt `yml`.
fn found(rule: &str, yml: &str, text: &str) -> Vec<String> {
    lint_with(text, &config_with_detekt(yml))
        .into_iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| format!("{}:{}: {}", finding.line, finding.column, finding.message))
        .collect()
}

const LONG_METHOD: &str = "complexity:\n  LongMethod:\n    threshold: 4\n";

#[test]
fn long_method_counts_code_lines_only() {
    let text = "fun a() {\n  // note\n\n  val x = 1\n  /* more\n  text */\n  val y = 2\n}\n";
    assert_eq!(
        found("LongMethod", LONG_METHOD, text),
        ["1:5: The function a is too long (4). The maximum length is 4."]
    );
    let short = "fun a() {\n  val x = 1\n}\n";
    assert_eq!(
        found("LongMethod", LONG_METHOD, short),
        Vec::<String>::new()
    );
}

#[test]
fn long_method_counts_every_line_of_a_raw_string() {
    let text = "fun a() {\n  val s = \"\"\"\n\n  x\n  \"\"\"\n}\n";
    assert_eq!(
        found("LongMethod", LONG_METHOD, text),
        ["1:5: The function a is too long (6). The maximum length is 4."]
    );
}

#[test]
fn long_method_takes_nested_functions_off_an_outermost_function_only() {
    let text = "fun outer() {\n  fun mid() {\n    val a = 1\n    fun inner() {\n      val b = 1\n    }\n  }\n}\n";
    let yml = "complexity:\n  LongMethod:\n    threshold: 3\n";
    assert_eq!(
        found("LongMethod", yml, text),
        [
            "2:7: The function mid is too long (6). The maximum length is 3.",
            "4:9: The function inner is too long (3). The maximum length is 3."
        ]
    );
}

#[test]
fn long_method_counts_an_expression_body() {
    let text = "fun d(): Int =\n  1 +\n  2 +\n  3 +\n  4\n";
    assert_eq!(
        found("LongMethod", LONG_METHOD, text),
        ["1:5: The function d is too long (4). The maximum length is 4."]
    );
}

const PARAMETERS: &str =
    "complexity:\n  LongParameterList:\n    functionThreshold: 3\n    constructorThreshold: 3\n";

#[test]
fn long_parameter_list_points_at_the_parenthesis() {
    let text = "fun f(a: Int, b: List<String>, c: (Int) -> Int = { it }) {}\n";
    assert_eq!(
        found("LongParameterList", PARAMETERS, text),
        [
            "1:6: The function f(a: Int, b: List<String>, c: (Int) -> Int) has too many parameters. The current threshold is set to 3."
        ]
    );
}

#[test]
fn long_parameter_list_skips_overrides_and_data_class_constructors() {
    let text = "interface I { fun f(a: Int, b: Int, c: Int) }\n\
                class C : I {\n  override fun f(a: Int, b: Int, c: Int) {}\n}\n\
                data class D(val a: Int, val b: Int, val c: Int)\n";
    assert_eq!(
        found("LongParameterList", PARAMETERS, text),
        [
            "1:20: The function f(a: Int, b: Int, c: Int) has too many parameters. The current threshold is set to 3."
        ]
    );
}

#[test]
fn long_parameter_list_checks_both_kinds_of_constructor() {
    let text = "class C(a: Int, b: Int, c: Int) {\n  constructor(a: Int, b: Int, c: Int, d: Int) : this(a, b, c)\n}\n";
    assert_eq!(found("LongParameterList", PARAMETERS, text).len(), 2);
}

#[test]
fn long_parameter_list_can_ignore_defaults() {
    let yml = "complexity:\n  LongParameterList:\n    functionThreshold: 3\n    ignoreDefaultParameters: true\n";
    let text = "fun f(a: Int, b: Int, c: Int = 1) {}\n";
    assert_eq!(found("LongParameterList", yml, text), Vec::<String>::new());
}

#[test]
fn the_default_thresholds_leave_a_small_file_alone() {
    let text = "package a\n\nclass A {\n  fun f(a: Int) = a\n}\n";
    assert_eq!(lint_text(text), []);
    assert_eq!(rule_names(text), Vec::<&str>::new());
}
