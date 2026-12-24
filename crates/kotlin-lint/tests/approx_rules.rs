//! The same-file versions of the detekt rules that need types.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::{config_with_detekt, lint_at, lint_text, lint_with, rule_names};

fn count(text: &str, rule: &str) -> usize {
    rule_names(text)
        .iter()
        .filter(|name| **name == rule)
        .count()
}

#[test]
fn every_double_bang_outside_tests_is_reported() {
    let text = "fun f(a: String?, b: List<String?>) = a!!.length + b[0]!!.length\n";
    assert_eq!(count(text, "UnsafeCallOnNullableType"), 2);
    let in_test = lint_at(
        "src/test/kotlin/A.kt",
        text,
        &support::config_with_detekt(""),
    );
    assert!(
        in_test
            .iter()
            .all(|found| found.rule != "UnsafeCallOnNullableType")
    );
}

#[test]
fn a_var_nothing_writes_to_could_be_a_val() {
    let text = "class A {\n  private var never = 1\n  private var written = 1\n  var shown = 1\n  fun f(): Int {\n    written += 1\n    var once = never\n    return once + written\n  }\n}\n";
    assert_eq!(count(text, "VarCouldBeVal"), 2);
}

#[test]
fn a_suspend_function_that_calls_nothing_is_redundant() {
    let text = "suspend fun idle() = 1\nsuspend fun busy() { work() }\n";
    assert_eq!(count(text, "RedundantSuspendModifier"), 1);
}

#[test]
fn a_forbidden_annotation_is_found_through_an_import_alias() {
    let config = config_with_detekt(
        "style:\n  ForbiddenAnnotation:\n    active: true\n    annotations:\n      - value: \"kotlin.Suppress\"\n        reason: \"no\"\n",
    );
    let text = "import kotlin.Suppress as Quiet\n\n@Quiet(\"x\")\nfun f() = 1\n\n@Deprecated(\"x\")\nfun g() = 1\n";
    let found: Vec<_> = lint_with(text, &config)
        .into_iter()
        .filter(|finding| finding.rule == "ForbiddenAnnotation")
        .map(|finding| finding.line)
        .collect();
    assert_eq!(found, [3]);
}

#[test]
fn a_boolean_property_needs_a_boolean_name() {
    let config = config_with_detekt(
        "naming:\n  BooleanPropertyNaming:\n    active: true\n    allowedPattern: \"^(is|has|can|should)[A-Z]\"\n",
    );
    let text = "class A(val open: Boolean, plain: Boolean) {\n  val done = false\n  val isDone = !plain\n  val size = 1\n}\n";
    let found = lint_with(text, &config);
    let count = found
        .iter()
        .filter(|finding| finding.rule == "BooleanPropertyNaming")
        .count();
    assert_eq!(count, 2);
}

#[test]
fn a_let_that_adds_nothing_is_reported() {
    let config = config_with_detekt("complexity:\n  UnnecessaryLet:\n    active: true\n");
    let text = "fun f(a: String?, b: String) {\n  println(a?.let { it.length })\n  println(a?.let { println(it) })\n  println(b.let { it.length })\n  println(a?.let { 1 } ?: 0)\n}\n";
    let found: Vec<_> = lint_with(text, &config)
        .into_iter()
        .filter(|finding| finding.rule == "UnnecessaryLet")
        .map(|finding| finding.line)
        .collect();
    assert_eq!(found, [2, 4]);
}

#[test]
fn private_function_nothing_mentions_is_reported() {
    let text = "class A {\n  private fun unused() = 1\n  private fun used() = 2\n  fun call() = used()\n}\n";
    assert_eq!(count(text, "UnusedPrivateMember"), 1);
}

#[test]
fn private_operator_and_referenced_functions_are_left_alone() {
    let text = "class A {\n  private operator fun plus(o: Int) = 1\n  private fun ref() = 1\n  fun r() = ::ref\n}\n";
    assert_eq!(count(text, "UnusedPrivateMember"), 0);
}

#[test]
fn a_name_only_a_comment_mentions_is_still_unused() {
    let text = "class A {\n  // unused\n  private fun unused() = 1\n}\n";
    assert_eq!(count(text, "UnusedPrivateMember"), 1);
}

#[test]
fn unused_private_property_constructor_parameter_and_local_are_reported() {
    let text = "class A(plain: Int, private val hidden: Int) {\n  private val unused = 1\n  fun f() { val local = 1 }\n}\n";
    assert_eq!(count(text, "UnusedPrivateProperty"), 4);
}

#[test]
fn used_and_allowed_properties_are_left_alone() {
    let text = "data class D(val a: Int, private val b: Int)\nclass A(x: Int) {\n  private val ignored = 1\n  val y = x\n}\n";
    assert_eq!(count(text, "UnusedPrivateProperty"), 0);
}

#[test]
fn unused_parameter_is_reported() {
    let text = "fun top(unused: Int, used: Int) = used\n";
    assert_eq!(count(text, "UnusedParameter"), 1);
}

#[test]
fn parameters_of_overridable_and_bodiless_functions_are_left_alone() {
    let text = "interface I { fun m(x: Int) }\nabstract class B : I {\n  override fun m(x: Int) {}\n  open fun n(y: Int) = 1\n  abstract fun o(z: Int)\n  protected fun p(w: Int) = 1\n}\nfun main(args: Array<String>) {}\n";
    assert_eq!(count(text, "UnusedParameter"), 0);
}

#[test]
fn a_suppressed_parameter_is_left_alone() {
    let text = "@Suppress(\"UnusedParameter\") fun f(a: Int) = 1\n";
    assert_eq!(count(text, "UnusedParameter"), 0);
}

#[test]
fn allowed_names_come_from_the_config() {
    let text = "fun top(unused: Int, used: Int) = used\n";
    let config = config_with_detekt(
        "style:\n  UnusedParameter:\n    active: true\n    allowedNames: 'unused'\n",
    );
    assert!(
        lint_with(text, &config)
            .iter()
            .all(|finding| finding.rule != "UnusedParameter")
    );
}

#[test]
fn the_finding_names_the_declaration() {
    let text = "class A {\n  private fun unused() = 1\n}\n";
    let found = lint_text(text);
    let finding = found
        .iter()
        .find(|item| item.rule == "UnusedPrivateMember")
        .expect("reported");
    assert_eq!((finding.line, finding.column), (2, 15));
}

#[test]
fn an_excluded_path_is_not_checked() {
    let text = "fun top(unused: Int) = 1\n";
    let config = config_with_detekt(
        "style:\n  UnusedParameter:\n    active: true\n    excludes: ['**/Skip.kt']\n",
    );
    assert!(
        lint_at("src/Skip.kt", text, &config)
            .iter()
            .all(|finding| finding.rule != "UnusedParameter")
    );
    assert!(
        lint_at("src/Keep.kt", text, &config)
            .iter()
            .any(|finding| finding.rule == "UnusedParameter")
    );
}
