//! The idiom rules: each fires where detekt 1.23.8 does and stays quiet on the near miss.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::{config_with_detekt, lint_text, lint_with};

/// The lines on which `rule` reports `text`.
fn lines(rule: &str, text: &str) -> Vec<usize> {
    lint_text(text)
        .iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| finding.line)
        .collect()
}

#[test]
fn not_null_checks() {
    let text = "fun a(x: Int?) = check(x != null)
fun b(x: Int?) = require(null != x) { \"m\" }
fun c(x: Int?) = check((x != null))
fun d(x: Int?) = check(x != null && x > 0)
";
    assert_eq!(lines("UseCheckNotNull", text), [1]);
    assert_eq!(lines("UseRequireNotNull", text), [2]);
}

#[test]
fn search_compared_with_null() {
    let text = "fun a(x: List<Int>) = x.find { it > 0 } != null
fun b(x: Set<Int>) = null == x.firstOrNull()
fun c(x: Repo) = x.find { it > 0 } != null
fun d(x: List<Int>) = x.findLast { it > 0 } != null
";
    assert_eq!(lines("UseAnyOrNoneInsteadOfFind", text), [1, 2]);
}

#[test]
fn filter_before_a_terminal_step() {
    let text = "fun a(x: List<Int>) = x.filter { it > 0 }.size
fun b(x: Sequence<Int>) = x.filter { it > 0 }.count()
fun c(x: String) = x.filter { it > 'a' }.count()
fun d(x: List<Int>) = x.filter { it > 0 }.first()
fun e(x: Repo) = x.filter { it > 0 }.count()
";
    assert_eq!(lines("UnnecessaryFilter", text), [1, 2]);
}

#[test]
fn map_that_changes_nothing() {
    let text = "fun a(x: List<Int>) = x.map { it }
fun b(x: Set<Int>) = x.map { n -> n }
fun c(x: Array<Int>) = x.map { it }
fun d(x: List<Int>) = x.map { if (it > 0) return@map 0; it }
";
    assert_eq!(lines("RedundantHigherOrderMapUsage", text), [1, 2]);
}

#[test]
fn emptiness_by_hand() {
    let text = "fun a(x: String?) = x == null || x.length == 0
fun b(x: List<Int>?) = x == null || x.isEmpty()
fun c(x: Sequence<Int>?) = x == null || x.count() == 0
fun d(x: Box?) = x == null || x.isEmpty()
fun e(x: List<Int>?) = x ?: emptyList()
fun f(x: List<Int>?) = x ?: listOf<Int>()
fun g(x: Collection<Int>?) = x ?: emptyList()
fun h(x: String?) = x ?: \"a\"
";
    assert_eq!(lines("UseIsNullOrEmpty", text), [1, 2]);
    assert_eq!(lines("UseOrEmpty", text), [5, 6]);
}

#[test]
fn fallbacks_on_what_is_never_null() {
    let text = "fun a(x: String) = x.orEmpty()
fun b(x: List<Int>) = x.isNullOrEmpty()
fun c() = listOfNotNull(\"a\")
fun d(x: String?) = x.orEmpty()
fun e(x: Box) = x.orEmpty()
fun f(x: String) = with(x) { listOfNotNull(other) }
fun <T> g(x: T) = listOfNotNull(x)
";
    assert_eq!(lines("UselessCallOnNotNull", text), [1, 2, 3]);
}

#[test]
fn public_classes_inside_an_internal_one() {
    let text = "internal class Outer {
    public class A
    public data class B(val x: Int)
    public enum class C { X }
    class D
}
class Open {
    public class E
}
";
    assert_eq!(lines("NestedClassesVisibility", text), [2]);
}

#[test]
fn abstract_classes_that_need_not_be() {
    let text = "abstract class A
abstract class B {
    fun go() = Unit
}
abstract class C {
    abstract fun go()
}
abstract class D {
    abstract fun go()
    fun stay() = Unit
}
abstract class E : Base() {
    fun go() = Unit
}
abstract class F {
    protected abstract fun go()
}
";
    assert_eq!(lines("UnnecessaryAbstractClass", text), [1, 2, 5]);
}

#[test]
fn private_classes_nothing_names() {
    let text = "private class Alone
private class Used
val used = Used()
private object Kept
";
    assert_eq!(lines("UnusedPrivateClass", text), [1]);
}

#[test]
fn object_literals_of_a_fun_interface() {
    let text = "fun interface Act {
    fun go()
}

val a = object : Act {
    override fun go() = println()
}

val b = object : Act {
    override fun go() = println(this)
}

val c = object : Runnable {
    override fun run() = println()
}
";
    assert_eq!(lines("ObjectLiteralToLambda", text), [5]);
}

#[test]
fn casts_by_hand() {
    let text = "fun a(x: Any) = if (x is Int) x else null
fun b(x: Any) = if (x !is Int) null else x
fun c(x: Box) = if (x.v is Int) x.v else null
fun d(x: Any) = if (x is Int) x else if (x is String) x else null
";
    assert_eq!(lines("SafeCast", text), [1, 2]);
}

#[test]
fn apply_around_one_member() {
    let text = "class Box { fun go() = Unit }
fun a(b: Box) {
    b.apply { go() }
}
fun b(b: Box) = b.apply { go() }
fun c(b: Box) {
    b.apply { println() }
}
";
    assert_eq!(lines("UnnecessaryApply", text), [3]);
}

#[test]
fn nullable_without_need() {
    let config = config_with_detekt("style:\n  CanBeNonNullable:\n    active: true\n");
    let text = "class A {
    val a: String? = \"a\"
    private var b: String? = \"b\"
    fun set() { b = null }
}
fun c(x: String?) = x!!.length
fun d(x: String?) {
    x?.length
}
fun e(x: String?) = x?.length
";
    let found: Vec<usize> = lint_with(text, &config)
        .iter()
        .filter(|finding| finding.rule == "CanBeNonNullable")
        .map(|finding| finding.line)
        .collect();
    assert_eq!(found, [2, 6, 7]);
}
