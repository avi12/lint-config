//! The style family against small files: what each rule flags and what detekt lets pass.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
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
  LateinitUsage:
    active: true
  UndocumentedPublicClass:
    active: true
  UndocumentedPublicFunction:
    active: true
  ForbiddenComment:
    active: true
    comments:
      - value: \"TODO\"
        reason: \"needs an owner\"
    allowedPatterns: 'TODO\\([A-Za-z0-9_-]+\\)'
  MagicNumber:
    active: true
    ignorePropertyDeclaration: true
    ignoreAnnotation: true
    ignoreNamedArgument: false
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
    let text = "fun f(b: Boolean) {\n    if (b) g()\n}\n";
    assert_eq!(lint_at("A.kt", text, &config_with_detekt("")).len(), 0);
}

#[test]
fn without_a_config_the_default_active_rules_still_run() {
    assert_eq!(lint_text("package a\n\nclass A\n"), []);
    assert_eq!(rule_names("package a\n\nclass A\n"), Vec::<&str>::new());
}

#[test]
fn magic_numbers_follow_the_preset_ignores_and_the_default_contexts() {
    let text = "\
const val LIMIT = 40
val top = 41

fun f(p: Int = 51): Int {
  val local = 52
  val small = 2
  val neg = -55
  return p * 37
}

fun g() = 11

fun h(): Int {
  return 12
}
";
    assert_eq!(found(text, "MagicNumber"), ["5:15", "7:14", "8:14"]);
    let in_tests = lint_at("src/test/A.kt", text, &config_with_detekt(PRESET));
    assert!(in_tests.iter().all(|finding| finding.rule != "MagicNumber"));
}

#[test]
fn forbidden_comments_are_found_unless_the_allowed_pattern_matches() {
    let text = "// TODO: a\n// TODO(avi): b\n// todo c\n/** TODO in kdoc */\nclass A\n";
    assert_eq!(found(text, "ForbiddenComment"), ["1:1", "4:4"]);
}

#[test]
fn lateinit_is_flagged_at_the_declaration() {
    let text = "class A {\n  @Inject lateinit var a: String\n}\n";
    assert_eq!(found(text, "LateinitUsage"), ["2:3"]);
}

#[test]
fn only_public_declarations_without_kdoc_need_documentation() {
    let text = "/** D. */\nclass A {\n  fun open() = 1\n  private fun hidden() = 1\n  override fun toString() = \"\"\n  /** D. */\n  fun fine() = 1\n}\nclass B\nprivate class C\n";
    assert_eq!(found(text, "UndocumentedPublicFunction"), ["3:7"]);
    assert_eq!(found(text, "UndocumentedPublicClass"), ["9:7"]);
}

#[test]
fn empty_blocks_are_flagged_at_the_brace_unless_a_comment_or_an_allowed_name_is_inside() {
    let text = "fun a() {\n}\nfun b() {\n  // c\n}\nfun c() {\n  try {\n    a()\n  } catch (e: Exception) {\n  } catch (ignored: Exception) {\n  }\n}\nclass D() {\n}\n";
    assert_eq!(found(text, "EmptyFunctionBlock"), ["1:9"]);
    assert_eq!(found(text, "EmptyCatchBlock"), ["9:26"]);
    assert_eq!(found(text, "EmptyDefaultConstructor"), ["13:8"]);
    assert_eq!(found(text, "EmptyClassBlock"), ["13:11"]);
    assert_eq!(found("", "EmptyKtFile"), ["1:1"]);
}

#[test]
fn exception_rules_follow_detekt_on_throws_and_catches() {
    let text = "\
fun f(a: Int) {
  if (a > 1) throw IllegalArgumentException(\"x\")
  throw Exception(\"y\")
}

fun g() {
  try {
    f(1)
  } catch (e: IllegalStateException) {
    println(\"x\")
  }
}
";
    assert_eq!(found(text, "UseRequire"), ["2:14"]);
    assert_eq!(found(text, "TooGenericExceptionThrown"), ["3:3"]);
    assert_eq!(found(text, "SwallowedException"), ["9:12"]);
    assert_eq!(found(text, "ThrowsCount"), Vec::<String>::new());
}

#[test]
fn call_and_loop_rules_read_the_syntax() {
    let text = "\
fun f(list: List<Int>) {
  for (i in 5..1) {
    println(i)
  }
  list.map { it -> it }
  System.gc()
  while (true) {
    if (list.isEmpty()) break
    continue
  }
}
";
    assert_eq!(found(text, "InvalidRange"), ["2:13"]);
    assert_eq!(found(text, "ExplicitItLambdaParameter"), ["5:12"]);
    assert_eq!(found(text, "ExplicitGarbageCollectionCall"), ["6:10"]);
    assert_eq!(found(text, "LoopWithTooManyJumpStatements"), ["7:3"]);
}

#[test]
fn wildcard_imports_and_the_final_newline() {
    let text = "import a.b.*\nimport java.util.*\nclass A";
    assert_eq!(found(text, "WildcardImport"), ["1:1"]);
    assert_eq!(found(text, "NewLineAtEndOfFile"), ["3:8"]);
}

#[test]
fn declaration_rules_read_modifiers_and_class_shape() {
    let text = "\
class A : Serializable {
  final private fun a() = 1
  protected fun b() = 2
  override fun equals(other: Any?) = true
}

class B {
  companion object {
    val x = 1
  }
}
";
    assert_eq!(found(text, "ModifierOrder"), ["2:3"]);
    assert_eq!(found(text, "ProtectedMemberInFinalClass"), ["3:3"]);
    assert_eq!(found(text, "SerialVersionUIDInSerializableClass"), ["1:7"]);
    assert_eq!(found(text, "EqualsWithHashCodeExist"), ["1:7"]);
    assert_eq!(found(text, "EqualsAlwaysReturnsTrueOrFalse"), ["4:16"]);
    assert_eq!(found(text, "UtilityClassWithPublicConstructor"), ["7:1"]);
    assert_eq!(found(text, "MayBeConst"), ["9:9"]);
    assert_eq!(
        found(text, "FunctionOnlyReturningConstant"),
        ["2:21", "3:17"]
    );
}

#[test]
fn iterator_array_literal_and_locale_rules() {
    let text = "\
@Anno(arrayOf(\"a\"))
class A : Iterator<Int> {
  override fun hasNext() = next() > 1
  override fun next() = 1
}

fun f() = String.format(\"%s\", 1)
";
    assert_eq!(found(text, "UseArrayLiteralsInAnnotations"), ["1:7"]);
    assert_eq!(found(text, "IteratorHasNextCallsNextMethod"), ["2:7"]);
    assert_eq!(
        found(text, "IteratorNotThrowingNoSuchElementException"),
        ["2:7"]
    );
    assert_eq!(found(text, "ImplicitDefaultLocale"), ["7:11"]);
}

#[test]
fn an_else_branch_that_is_qualified_or_binary_is_left_alone() {
    let text = "fun f(b: Boolean, x: Any) = if (b) 1 else x.hashCode()\nfun g(b: Boolean) = if (b) 1 else 2\n";
    assert_eq!(
        found(text, "BracesOnIfStatements"),
        ["1:29", "2:21", "2:30"]
    );
}
