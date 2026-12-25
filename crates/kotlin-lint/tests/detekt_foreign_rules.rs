//! What detekt 1.23.8 leaves alone, found by comparing the two on other projects' code.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use kotlin_lint::config::{Config, DetektConfig};
use support::lint_at;

/// The preset rules these tests switch on.
const SWITCHED_ON: &str = "naming:\n  ClassNaming:\n    active: true\n  VariableMinLength:\n    active: true\n    minimumVariableNameLength: 2\npotential-bugs:\n  UnsafeCallOnNullableType:\n    active: true\n  LateinitUsage:\n    active: true\ncomments:\n  UndocumentedPublicClass:\n    active: true\n  UndocumentedPublicFunction:\n    active: true\n";

/// The `line:column` of what `rule` finds in `text`, read as the file at `path`.
fn found_at(path: &str, text: &str, rule: &str) -> Vec<String> {
    let mut config = Config::default();
    config.detekt.merge(DetektConfig::parse(SWITCHED_ON));
    lint_at(path, text, &config)
        .iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| format!("{}:{}", finding.line, finding.column))
        .collect()
}

fn found(text: &str, rule: &str) -> Vec<String> {
    found_at("A.kt", text, rule)
}

#[test]
fn suppress_hides_detekt_rules_by_name_alias_and_set() {
    let text = "class bad_one\n@Suppress(\"ClassName\")\nclass bad_two\n@Suppress(\"detekt:naming\")\nclass bad_three\n";
    assert_eq!(found(text, "ClassNaming"), ["1:7"]);
}

#[test]
fn default_excludes_leave_out_test_folders() {
    let text = "fun f(x: String?) = x!!\n";
    let rule = "UnsafeCallOnNullableType";
    assert_eq!(found_at("src/main/A.kt", text, rule), ["1:21"]);
    assert_eq!(found_at("src/jvmTest/A.kt", text, rule), [""; 0]);
}

#[test]
fn a_negated_not_null_assertion_starts_at_its_value() {
    assert_eq!(
        found("fun f(x: Boolean?) = !x!!\n", "UnsafeCallOnNullableType"),
        ["1:23"]
    );
}

#[test]
fn naming_stops_at_what_it_has_checked() {
    let text = "class Outer {\n  inner class bad_one\n}\nval ok = run {\n  val a = 1\n}\n";
    assert_eq!(found(text, "ClassNaming"), [""; 0]);
    assert_eq!(found(text, "VariableMinLength"), [""; 0]);
}

#[test]
fn a_script_is_not_held_to_the_rules_of_detekt() {
    let text = "class Undocumented {\n  fun f(x: Int) = if (x > 1) 2 else 3\n}\n";
    let has_detekt = |path: &str| {
        lint_at(path, text, &Config::default())
            .iter()
            .any(|finding| finding.tool == kotlin_lint::finding::Tool::Detekt)
    };
    assert!(has_detekt("a.kt"));
    assert!(!has_detekt("a.gradle.kts"));
}

#[test]
fn a_constructor_on_a_line_of_its_own_leaves_the_class_whole() {
    let text = "/** D. */\nactual open class Bytes\ninternal actual constructor(\n  val data: Int,\n) : Any() {\n  fun open() = data\n}\n";
    assert_eq!(found(text, "UndocumentedPublicFunction"), ["6:7"]);
    let many = "  fun f() {}\n".repeat(12);
    let text = format!("open class A\ninternal actual constructor(x: Int) {{\n{many}}}\n");
    assert_eq!(found(&text, "TooManyFunctions"), ["1:12"]);
}

#[test]
fn documentation_is_asked_of_what_can_be_seen_from_outside() {
    let text = "/** E. */\nenum class E {\n  ONE {\n    fun inEntry() {}\n  };\n\n  // why\n  companion object\n}\nval literal = object : Any() {\n  fun hidden() {}\n}\n@Api // why\n@Other\nconst val SIZE = 1\n@Keep\nannotation class Marked\n";
    assert_eq!(found(text, "UndocumentedPublicFunction"), ["4:9"]);
    assert_eq!(found(text, "UndocumentedPublicClass"), ["7:3", "17:18"]);
}

#[test]
fn a_private_function_is_unused_when_only_its_name_is_shared() {
    let text = "class A {\n  private fun once() = 1\n  fun once(a: Int) = \"once\"\n}\n";
    assert_eq!(found(text, "UnusedPrivateMember"), ["2:15"]);
}

#[test]
fn an_overload_is_unused_when_no_call_fits_it() {
    let text = "class A {\n  private fun f(a: Int) = 1\n  private fun f(a: Int, b: Int = 1, c: Int) = f(a)\n  private fun g(a: Int) = 1\n  private fun g(vararg a: Int) = g(1, 2)\n  private fun h(a: Int) = 1\n  private fun h() = ::h\n}\n";
    assert_eq!(found(text, "UnusedPrivateMember"), ["3:15", "4:15"]);
}

#[test]
fn a_property_is_unused_when_only_other_declarations_have_its_name() {
    let text = "enum class E(key: Int) {\n  A(1),\n}\nfun f(key: Int) {\n  // key\n  for ((left, right) in all) println(left)\n  when (val state = 1) {\n    else -> {}\n  }\n}\nprivate val slow by lazy { 1 }\n";
    assert_eq!(
        found(text, "UnusedPrivateProperty"),
        ["1:14", "6:15", "7:13", "11:13"]
    );
}

#[test]
fn numbers_are_read_as_java_reads_them() {
    let text = "@Api\nconst val SIZE = 28\nfun f(x: Long) = listOf(x and -0x1000000, 0b111u, x and 0x00ff000000000000L)\n";
    assert_eq!(found(text, "MagicNumber"), ["3:57"]);
}

#[test]
fn a_finding_starts_where_detekt_starts_it() {
    let text = "class A {\n  // why\n  lateinit var a: String\n\n  /** D. */\n  private var b = 1\n\n  fun f() {\n    outer@ while (true) {\n      if (b > 1) break\n      if (b > 2) continue\n    }\n  }\n}\n";
    assert_eq!(found(text, "LateinitUsage"), ["2:3"]);
    assert_eq!(found(text, "VarCouldBeVal"), ["5:3"]);
    assert_eq!(found(text, "LoopWithTooManyJumpStatements"), ["9:12"]);
}

#[test]
fn a_typed_or_second_it_is_found_too() {
    let text = "val a = { it: Int -> 1 }\nval b = { x, it -> 1 }\nval c = { x: Int -> 1 }\n";
    assert_eq!(found(text, "ExplicitItLambdaParameter"), ["1:9", "2:9"]);
}

#[test]
fn data_classes_and_expression_bodies_are_left_alone() {
    let text = "data class A(\n  val x: Int,\n) {\n  override fun hashCode(): Int {\n    return x\n  }\n}\n";
    assert_eq!(found(text, "EqualsWithHashCodeExist"), [""; 0]);
    let text = "fun f(x: Int?) = g(x ?: throw A(\"\"), x ?: throw A(\"\"), x ?: throw A(\"\"))\n";
    assert_eq!(found(text, "ThrowsCount"), [""; 0]);
}

#[test]
fn a_misread_class_beside_another_does_not_make_it_look_alone() {
    let text = "@Flaky // why\n@Timeout(30)\nopen class A\n@Slow\nclass B : A()\n";
    assert_eq!(found(text, "MatchingDeclarationName"), [""; 0]);
    let text = "class A(b: B) : B by b {\n  fun x() {}\n\n  companion object {\n    private val NOTHING = Any()\n  }\n}\n";
    assert_eq!(found(text, "VariableNaming"), [""; 0]);
}

#[test]
fn a_class_on_one_line_and_what_follows_it_are_read() {
    let text = "class A { fun a() { println(78) } }\nfun late() { println(80) }\n";
    assert_eq!(found(text, "MagicNumber"), ["1:29", "2:22"]);
    let text = "class A { val a: Int? = null }\nclass B { class C { var b = 5 } }\n";
    assert_eq!(found(text, "VariableMinLength"), ["1:15", "2:25"]);
}

#[test]
fn a_data_class_is_passed_with_all_it_holds() {
    let text = "data class A(val x: Int) {\n  class B {\n    override fun hashCode() = 1\n  }\n}\nclass C {\n  data class D(val x: Int)\n  override fun hashCode() = 1\n}\n";
    assert_eq!(found(text, "EqualsWithHashCodeExist"), ["6:7"]);
}

#[test]
fn an_annotated_value_may_be_constant_only_when_it_is_a_field() {
    let text = "@Api val a = 1\n@Api(\"x\")\nval b = 1\n@get:Api val c = 1\n@Api @JvmField val d = 1\nval e = 1\n@kotlin.jvm.JvmField val f = 1\n";
    assert_eq!(found(text, "MayBeConst"), ["5:20", "6:5"]);
}

#[test]
fn a_constant_after_two_annotations_holds_no_magic_number() {
    let text = "@Api @Beta const val SIZE = 55\nfun f() = listOf(- 55, -56)\n";
    assert_eq!(found(text, "MagicNumber"), ["2:25"]);
}
