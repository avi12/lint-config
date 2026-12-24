//! The complexity rules against small files, with thresholds low enough to reach.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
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
    let text = "interface I {\n  fun f(a: Int, b: Int, c: Int)\n}\n\
                class C : I {\n  override fun f(a: Int, b: Int, c: Int) {}\n}\n\
                data class D(val a: Int, val b: Int, val c: Int)\n";
    assert_eq!(
        found("LongParameterList", PARAMETERS, text),
        [
            "2:8: The function f(a: Int, b: Int, c: Int) has too many parameters. The current threshold is set to 3."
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
    // the default indent of ktlint is four spaces
    let text = "package a\n\nclass A {\n    fun f(a: Int) = a\n}\n";
    assert_eq!(lint_text(text), []);
    assert_eq!(rule_names(text), Vec::<&str>::new());
}

const FUNCTIONS: &str = "complexity:\n  TooManyFunctions:\n    thresholdInFiles: 3\n    thresholdInClasses: 3\n    thresholdInObjects: 3\n    thresholdInInterfaces: 3\n    thresholdInEnums: 3\n";

#[test]
fn too_many_functions_counts_what_each_holder_declares_itself() {
    let text = "class A {\n  fun a1() {}\n  fun a2() {}\n  private fun a3() {\n    fun local() {}\n  }\n  companion object {\n    fun c1() {}\n  }\n}\n";
    assert_eq!(
        found("TooManyFunctions", FUNCTIONS, text),
        [
            "1:7: Class 'A' with '3' functions detected. Defined threshold inside classes is set to '3'"
        ]
    );
}

#[test]
fn too_many_functions_names_each_kind_of_holder() {
    let text = "object O {\n  fun a() {}\n  fun b() {}\n  fun c() {}\n}\nenum class E {\n  X;\n  fun a() {}\n  fun b() {}\n  fun c() {}\n}\n/** doc */\nclass K {\n  companion object {\n    fun a() {}\n    fun b() {}\n    fun c() {}\n  }\n}\n";
    let messages = found("TooManyFunctions", FUNCTIONS, text);
    assert_eq!(
        messages,
        [
            "1:8: Object 'O' with '3' functions detected. Defined threshold inside objects is set to '3'",
            "6:12: Enum class 'E' with '3' functions detected. Defined threshold inside enum classes is set to '3'",
            "14:3: Object 'Companion' with '3' functions detected. Defined threshold inside objects is set to '3'"
        ]
    );
}

#[test]
fn too_many_functions_counts_top_level_functions_of_the_file() {
    let text = "fun a() {}\nfun b() {}\nfun c() {}\n";
    assert_eq!(
        found("TooManyFunctions", FUNCTIONS, text),
        [
            "1:1: File 'A.kt' with '3' functions detected. Defined threshold inside files is set to '3'"
        ]
    );
}

#[test]
fn too_many_functions_can_leave_private_and_overridden_out() {
    let yml = "complexity:\n  TooManyFunctions:\n    thresholdInClasses: 3\n    ignorePrivate: true\n    ignoreOverridden: true\n";
    let text = "class A {\n  fun a() {}\n  private fun b() {}\n  override fun toString() = \"\"\n  fun c() {}\n}\n";
    assert_eq!(found("TooManyFunctions", yml, text), Vec::<String>::new());
}

const LARGE: &str = "complexity:\n  LargeClass:\n    threshold: 4\n";

#[test]
fn large_class_takes_the_classes_inside_it_off() {
    let text =
        "class Outer {\n  val a = 1\n  class Inner {\n    val b = 1\n    val c = 1\n  }\n}\n";
    assert_eq!(
        found("LargeClass", LARGE, text),
        ["3:9: Class Inner is too large. Consider splitting it into smaller pieces."]
    );
}

#[test]
fn large_class_names_a_companion_at_its_documentation() {
    let text =
        "class K {\n  /** doc */\n  companion object {\n    val a = 1\n    val b = 1\n  }\n}\n";
    assert_eq!(
        found("LargeClass", LARGE, text),
        ["2:3: Class Companion is too large. Consider splitting it into smaller pieces."]
    );
}

const CONDITION: &str = "complexity:\n  ComplexCondition:\n    threshold: 4\n";

#[test]
fn complex_condition_counts_the_parts_joined_by_logical_operators() {
    let text = "fun f(a: Boolean, b: Boolean, c: Boolean, d: Boolean) {\n  if (a && b || c && d) {}\n  if (a && b || c) {}\n  while (a && b && c && d && a) {}\n}\n";
    assert_eq!(
        found("ComplexCondition", CONDITION, text),
        [
            "2:7: This condition is too complex (4). Defined complexity threshold for conditions is set to '4'",
            "4:10: This condition is too complex (5). Defined complexity threshold for conditions is set to '4'"
        ]
    );
}

#[test]
fn complex_condition_leaves_a_lone_logical_expression_alone() {
    let yml = "complexity:\n  ComplexCondition:\n    threshold: 1\n";
    let text = "fun f(a: Boolean, b: Boolean) {\n  if (a && b) {}\n}\n";
    assert_eq!(found("ComplexCondition", yml, text), Vec::<String>::new());
}

const DEPTH: &str = "complexity:\n  NestedBlockDepth:\n    threshold: 3\n";

#[test]
fn nested_block_depth_counts_ifs_loops_when_try_and_scope_calls() {
    let text = "fun f(a: Boolean) {\n  for (i in 1..2) {\n    try {\n      x.let {\n        a.hashCode()\n      }\n    } catch (e: Exception) {}\n  }\n}\n";
    assert_eq!(
        found("NestedBlockDepth", DEPTH, text),
        ["1:5: Function f is nested too deeply."]
    );
}

#[test]
fn nested_block_depth_does_not_count_else_if_or_a_branch_without_braces() {
    let text = "fun f(a: Boolean) {\n  if (a) {\n  } else if (a) {\n  } else if (a) {\n  }\n  if (a) if (a) if (a) a.hashCode()\n}\n";
    assert_eq!(found("NestedBlockDepth", DEPTH, text), Vec::<String>::new());
}

#[test]
fn nested_block_depth_does_not_look_into_other_calls() {
    let text = "fun f(a: Boolean) {\n  if (a) {\n    if (a) {\n      foo {\n        if (a) {}\n      }\n    }\n  }\n}\n";
    assert_eq!(found("NestedBlockDepth", DEPTH, text), Vec::<String>::new());
}

const CYCLOMATIC: &str = "complexity:\n  CyclomaticComplexMethod:\n    threshold: 8\n";

#[test]
fn cyclomatic_complexity_counts_each_path() {
    let text = "fun f(a: Boolean, b: Int?) {\n  if (a && a || a) {\n    for (i in 1..2) {\n      when (i) {\n        1 -> {}\n        else -> {}\n      }\n    }\n  }\n  b ?: return\n}\n";
    assert_eq!(
        found("CyclomaticComplexMethod", CYCLOMATIC, text),
        [
            "1:5: The function f appears to be too complex based on Cyclomatic Complexity (complexity: 8). Defined complexity threshold for methods is set to '8'"
        ]
    );
}

#[test]
fn cyclomatic_complexity_counts_scope_calls_with_a_lambda_and_catch_clauses() {
    let text = "fun f(items: List<Int>) {\n  items.forEach { it }\n  items.let { it }\n  items.also { it }\n  items.map { it }\n  try {\n    g()\n  } catch (e: Exception) {\n  } catch (e: Error) {\n  }\n  items.let(::g)\n}\n";
    let yml = "complexity:\n  CyclomaticComplexMethod:\n    threshold: 6\n";
    assert_eq!(
        found("CyclomaticComplexMethod", yml, text),
        [
            "1:5: The function f appears to be too complex based on Cyclomatic Complexity (complexity: 6). Defined complexity threshold for methods is set to '6'"
        ]
    );
}

#[test]
fn cyclomatic_complexity_skips_functions_in_anonymous_objects_and_inside_functions() {
    let yml = "complexity:\n  CyclomaticComplexMethod:\n    threshold: 2\n";
    let text = "fun f(a: Boolean) {\n  fun local() {\n    if (a) {}\n  }\n  val o = object : Runnable {\n    override fun run() {\n      if (a) {}\n    }\n  }\n}\n";
    assert_eq!(
        found("CyclomaticComplexMethod", yml, text),
        [
            "1:5: The function f appears to be too complex based on Cyclomatic Complexity (complexity: 3). Defined complexity threshold for methods is set to '2'"
        ]
    );
}

#[test]
fn cognitive_complexity_adds_nesting_and_boolean_runs() {
    let text = "fun f(a: Boolean, b: Boolean, c: Boolean) {\n  if (a && b || c) {\n    for (i in 1..2) {\n      if (a) {}\n    }\n  } else {\n  }\n}\n";
    let yml = "complexity:\n  CognitiveComplexMethod:\n    threshold: 9\n";
    assert_eq!(
        found("CognitiveComplexMethod", yml, text),
        [
            "1:5: The function f appears to be too complex based on Cognitive Complexity (complexity: 9). Defined complexity threshold for methods is set to '9'"
        ]
    );
}

#[test]
fn cognitive_complexity_counts_a_call_of_the_function_itself() {
    let text = "fun f(n: Int): Int {\n  return f(n - 1)\n}\nfun g(n: Int): Int {\n  return other.g(n - 1)\n}\n";
    let yml = "complexity:\n  CognitiveComplexMethod:\n    threshold: 1\n";
    assert_eq!(
        found("CognitiveComplexMethod", yml, text),
        [
            "1:5: The function f appears to be too complex based on Cognitive Complexity (complexity: 1). Defined complexity threshold for methods is set to '1'"
        ]
    );
}
