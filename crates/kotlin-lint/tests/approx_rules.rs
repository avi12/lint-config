//! The same-file versions of detekt's `Unused*` rules, and the type-bound rules that stay silent.

mod support;

use support::{config_with_detekt, lint_at, lint_text, lint_with, rule_names};

fn count(text: &str, rule: &str) -> usize {
    rule_names(text)
        .iter()
        .filter(|name| **name == rule)
        .count()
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
fn rules_that_need_a_classpath_report_nothing() {
    let text = "class A {\n  fun check(value: String?) = value!!.length\n  fun cast(n: Int): String = n as String\n  fun lets(s: String) = s.let { it.length }\n}\n";
    let names = rule_names(text);
    for rule in [
        "UnsafeCallOnNullableType",
        "UnsafeCast",
        "UnnecessaryLet",
        "CanBeNonNullable",
    ] {
        assert!(!names.contains(&rule), "{rule} must stay silent");
    }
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
