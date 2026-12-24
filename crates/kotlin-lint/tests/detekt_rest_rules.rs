//! The remaining coroutine, naming and performance rules: each expectation is what detekt 1.23.8 reports.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use kotlin_lint::config::Config;
use support::lint_at;

/// The `line:column` of what `rule` finds in `text`, read as the file at `path`.
fn found_at(path: &str, text: &str, rule: &str) -> Vec<String> {
    lint_at(path, text, &Config::default())
        .iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| format!("{}:{}", finding.line, finding.column))
        .collect()
}

fn found(text: &str, rule: &str) -> Vec<String> {
    found_at("A.kt", text, rule)
}

#[test]
fn a_dispatcher_is_flagged_outside_parameter_defaults() {
    let text = "import kotlinx.coroutines.Dispatchers\nimport kotlinx.coroutines.Dispatchers.IO\n\nclass A(d: Any = Dispatchers.IO) {\n  private val x = Dispatchers.Default\n  fun f() = g(IO, Dispatchers.Main)\n}\n";
    assert_eq!(found(text, "InjectDispatcher"), ["5:31", "6:15"]);
    let foreign = "import my.Dispatchers\n\nval x = Dispatchers.IO\n";
    assert_eq!(found(foreign, "InjectDispatcher"), [""; 0]);
}

#[test]
fn a_package_must_end_the_folder_path() {
    let text = "/** Doc. */\npackage a.`b`\n";
    let rule = "InvalidPackageDeclaration";
    assert_eq!(found_at("src/a/b/A.kt", text, rule), [""; 0]);
    assert_eq!(found_at("src/xa/b/A.kt", text, rule), ["2:1"]);
    assert_eq!(found_at("src/A.kt", "class A\n", rule), [""; 0]);
}

#[test]
fn a_member_named_after_its_class_is_flagged_unless_a_factory() {
    let text = "class Ab {\n  val ab = 1\n  override fun ab() = 1\n  companion object {\n    fun ab(): Ab = Ab()\n    fun ab(x: Int): Int = x\n    fun ab(x: Long) = Ab()\n  }\n}\n\ninterface Cd {\n  fun cd()\n}\n";
    assert_eq!(found(text, "MemberNameEqualsClassName"), ["2:3", "6:5"]);
}

#[test]
fn a_local_name_hiding_a_local_one_is_flagged() {
    let text = "class A(val kept: Int, plain: Int) {\n  init {\n    val kept = 1\n    val plain = 1\n  }\n  fun f(x: Int) {\n    val x = x\n    g { x -> x }\n    fun h(x: Int) = x\n    val y = run { val y = 1; y }\n    g { (x, z) -> x }\n  }\n}\n";
    assert_eq!(found(text, "NoNameShadowing"), ["4:9", "7:9", "8:9"]);
}

#[test]
fn the_implicit_it_is_flagged_only_between_scope_functions() {
    let text = "fun f() {\n  a.let { it.let { it } }\n  a.let { run { it.let { b } } }\n  a.map { it.map { it } }\n}\n";
    assert_eq!(found(text, "NoNameShadowing"), ["2:18"]);
}

#[test]
fn boxed_primitive_arrays_are_flagged() {
    let text = "class A(val a: Array<Int>) {\n  val b = arrayOf(1, 2)\n  val c: Array<Number> = arrayOf(1)\n  val d = emptyArray<Int>()\n  fun f(x: Array<kotlin.Int>, y: Array<String>) = x as Array<Int>\n}\n";
    assert_eq!(found(text, "ArrayPrimitive"), ["1:16", "2:11", "4:11"]);
}

#[test]
fn for_each_on_a_range_is_flagged_outside_tests() {
    let text = "fun f(r: IntRange) {\n  (1..10).forEach { }\n  1.until(2).reversed().forEach { }\n  r.forEach { }\n  (1..2).forEachIndexed { _, _ -> }\n}\n";
    let rule = "ForEachOnRange";
    assert_eq!(found(text, rule), ["2:4", "3:3"]);
    assert_eq!(found_at("src/test/A.kt", text, rule), [""; 0]);
}

#[test]
fn spreading_an_existing_array_is_flagged() {
    let text = "fun f(x: Array<String>, vararg y: String) {\n  g(*x)\n  g(*y)\n  g(*arrayOf(\"a\"))\n  g(*IntArray(1))\n  g(*make())\n}\n";
    assert_eq!(found(text, "SpreadOperator"), ["2:4", "6:4"]);
}

#[test]
fn a_wrapper_built_only_to_be_printed_is_flagged() {
    let text = "fun f() {\n  Integer(1).toString()\n  Integer(1).toString(2)\n  print(Integer(1).toString())\n  java.lang.Integer(1).toString()\n}\n";
    assert_eq!(found(text, "UnnecessaryTemporaryInstantiation"), ["2:3"]);
}
