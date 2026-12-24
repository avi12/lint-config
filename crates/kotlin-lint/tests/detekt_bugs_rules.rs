//! Detekt's potential-bugs and exceptions rules done from syntax: what each flags and where it stays
//! quiet. The places are those detekt 1.23.8 reports with type resolution.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::lint_text;

/// The `line:column` of each finding of `rule` on `text`.
fn found(text: &str, rule: &str) -> Vec<String> {
    lint_text(text)
        .iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| format!("{}:{}", finding.line, finding.column))
        .collect()
}

#[test]
fn referential_equality_reads_the_left_side_only() {
    let text =
        "fun f(a: String?, b: Any) {\n  a === b\n  b === a\n  \"x\" !== a\n  null === a\n}\n";
    assert_eq!(found(text, "AvoidReferentialEquality"), ["2:3", "4:3"]);
}

#[test]
fn mutable_collection_vars_are_flagged() {
    let text = "class A(var p: MutableList<Int>) {\n  var a = mutableListOf(1)\n  var b: MutableSet<Int>? = null\n  val c = mutableListOf(1)\n  var d: List<Int> = mutableListOf()\n  var e = listOf(1).toMutableList()\n  var f = ArrayList<Int>()\n}\n";
    assert_eq!(
        found(text, "DoubleMutabilityForCollection"),
        ["2:3", "3:3", "6:3"]
    );
}

#[test]
fn a_shadowed_factory_is_not_the_library_one() {
    let text = "fun mutableListOf() = 1\nvar a = mutableListOf()\n";
    assert_eq!(found(text, "DoubleMutabilityForCollection"), [""; 0]);
}

#[test]
fn ignored_results_of_checked_functions_and_sequences() {
    let text = "annotation class CheckResult\n@CheckResult\nfun must() = 1\nfun free() = 1\nfun f() {\n  must()\n  free()\n  sequenceOf(1).map { it }\n  listOf(1).asSequence().toList()\n  val a = must()\n  run { must() }\n}\n";
    assert_eq!(found(text, "IgnoredReturnValue"), ["6:3", "8:17"]);
}

#[test]
fn a_member_of_a_supertype_may_take_a_top_level_name() {
    let text = "annotation class CheckResult\n@CheckResult\nfun must() = 1\nclass A : Base() {\n  fun f() {\n    must()\n  }\n}\n";
    assert_eq!(found(text, "IgnoredReturnValue"), [""; 0]);
}

#[test]
fn not_null_assertion_on_a_get_of_a_map() {
    let text = "fun f(m: Map<String, Int>, n: MutableMap<String, Int>, l: List<Int?>) {\n  m[\"a\"]!!\n  m.get(\"a\")!!\n  n[\"a\"]!!\n  l[0]!!\n}\n";
    assert_eq!(
        found(text, "MapGetWithNotNullAssertionOperator"),
        ["2:3", "3:3"]
    );
}

#[test]
fn needless_not_null_operators_and_safe_calls() {
    let text = "class Own\nfun <T> f(s: String, n: String?, t: T, o: Own, u: Unknown) {\n  s!!\n  n!!\n  t!!\n  u!!\n  o?.hashCode()\n  n?.length\n  s?.length?.plus(1)\n}\n";
    assert_eq!(found(text, "UnnecessaryNotNullOperator"), ["3:3"]);
    assert_eq!(found(text, "UnnecessarySafeCall"), ["7:3", "9:3"]);
}

#[test]
fn a_lambda_receiver_may_own_a_member_name() {
    let text = "class A(val s: String) {\n  fun f(b: B) = b.run { s?.length }\n  fun g() = this?.f(B())\n}\n";
    assert_eq!(found(text, "UnnecessarySafeCall"), ["3:13"]);
}

#[test]
fn casts_that_cannot_succeed() {
    let text = "open class P\nclass Q : P()\nclass R\nfun f(p: P, r: R, x: Any, i: Int?) {\n  \"a\" as Int\n  r as P\n  p as Q\n  x as String\n  i as String\n  i as? Int\n  null as String?\n}\n";
    assert_eq!(found(text, "UnsafeCast"), ["5:3", "6:3", "9:3"]);
}

#[test]
fn signs_that_start_a_line_and_go_unused() {
    let text = "fun f(x: Int, s: String) {\n  val y = 1\n    - x\n  +s\n  run { -x }\n  if (x > 0) -1 else 1\n}\n";
    assert_eq!(found(text, "UnusedUnaryOperator"), ["3:5"]);
}

#[test]
fn postfix_steps_whose_result_is_lost() {
    let text = "class A {\n  var p = 0\n  fun f(): Int {\n    var i = 0\n    i = i++\n    i = 1 + i++\n    val k = i++\n    return i++\n  }\n  fun g(): Int {\n    return p++\n  }\n}\n";
    assert_eq!(
        found(text, "UselessPostfixExpression"),
        ["5:9", "6:13", "8:12"]
    );
}

#[test]
fn returns_that_leave_a_finally_block() {
    let text = "fun f(l: List<Int>) {\n  try {\n  } finally {\n    l.forEach { return@forEach }\n    fun g() { return }\n    l.forEach { return }\n  }\n}\n";
    assert_eq!(found(text, "ReturnFromFinally"), ["6:17"]);
}
