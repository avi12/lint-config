//! The ktlint rules about declaration headers: what each reports, where, and what it leaves alone. The expected
//! places were read off ktlint 1.8.0 on the same text.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::lint_ktlint;

/// `line:column` of every finding of `rule` on `text`.
fn places(rule: &str, text: &str) -> Vec<String> {
    let mut found = lint_ktlint(text);
    found.retain(|finding| finding.rule == rule);
    found.sort_by_key(|finding| (finding.line, finding.column));
    found
        .iter()
        .map(|finding| format!("{}:{}", finding.line, finding.column))
        .collect()
}

/// Each case is a rule, a text and where the rule fires on it.
fn assert_cases(cases: &[(&str, &str, &[&str])]) {
    for (rule, text, expected) in cases {
        assert_eq!(&places(rule, text), expected, "{rule} on {text}");
    }
}

#[test]
fn function_signature_takes_one_line_or_one_per_parameter() {
    let rule = "function-signature";
    assert_cases(&[
        (rule, "fun f(a: Int) = 1\n", &[]),
        (
            rule,
            "fun f(a: Int, b: Int) = 1\n",
            &["1:7", "1:15", "1:21"],
        ),
        (rule, "fun f(\n    a: Int,\n    b: Int\n) = 1\n", &[]),
        (
            rule,
            "fun f(\r\n    a: Int,\r\n    b: Int\r\n) = 1\r\n",
            &[],
        ),
        (rule, "fun f( a: Int ) = 1\n", &["1:8", "1:14"]),
        (rule, "fun f( ) = 1\n", &["1:7"]),
        (rule, "fun f(a: Int){\n}\n", &["1:14"]),
        (rule, "fun f(a: Int /* c */, b: Int) = 1\n", &[]),
    ]);
}

#[test]
fn function_signature_places_the_body() {
    let rule = "function-signature";
    let long = format!("fun f(a: Int) = \"{}\"\n", "a".repeat(120));
    assert_cases(&[
        (rule, "fun f(a: Int): Int =\n    1\n", &["1:21"]),
        (rule, "fun f(a: Int): Int = g {\n    1\n}\n", &["1:22"]),
        (
            rule,
            "fun f(a: Int): Int =\n    g {\n        1\n    }\n",
            &[],
        ),
        (
            rule,
            "fun f(\n    a: Int,\n    b: Int\n) = g {\n    1\n}\n",
            &[],
        ),
        (rule, "fun f(a: Int): Int = g(a)\n    .h()\n", &["1:22"]),
        (rule, &long, &["1:17"]),
    ]);
}

#[test]
fn class_signature_covers_parameters_supertypes_and_body() {
    let rule = "class-signature";
    assert_cases(&[
        (rule, "class A(val a: Int)\n", &["1:9", "1:19"]),
        (rule, "class A(\n    val a: Int\n) : B\n", &[]),
        (rule, "class A(\n    val a: Int\n) :\n    B\n", &["4:5"]),
        (rule, "class A()\n", &["1:8"]),
        (rule, "class A constructor()\n", &[]),
        (rule, "class A : B, C()\n", &["1:11", "1:14", "1:14"]),
        (rule, "class A : B (1)\n", &["1:12"]),
        (rule, "class A{\n    val a = 1\n}\n", &["1:8"]),
        (
            rule,
            "class A : B by object : B { val a = 1 }{\n    val b = 1\n}\n",
            &["1:40"],
        ),
        (rule, "val a = A::class\n", &[]),
    ]);
}

#[test]
fn parameter_lists_wrap_as_a_whole() {
    let rule = "parameter-list-wrapping";
    assert_cases(&[
        (rule, "fun f(a: Int,\n    b: Int) = 1\n", &["1:7", "2:11"]),
        (rule, "val f: (A,\n    B) -> C = g\n", &["1:9", "2:6"]),
        (rule, "val f = g { a,\n    b -> 1 }\n", &["1:13"]),
        (rule, "val f = g(1) { a,\n    b -> 1 }\n", &[]),
        (rule, "class A : B({ a,\n    b -> 1 })\n", &["1:15"]),
        (rule, "val f = when (a) {\n    b,\n    (c) -> 1\n}\n", &[]),
        (rule, "class A(@B val a: Int)\n", &["1:9", "1:22"]),
        (
            rule,
            "fun f\n(a: Int,\n    b: Int) = 1\n",
            &["2:1", "2:2", "3:11"],
        ),
    ]);
}

#[test]
fn long_elements_break_after_or_before_a_part() {
    let name = "a".repeat(110);
    let typed = format!("val {name}aaaa: Int = 1\n");
    let called = format!("val {name}: B = f(1)\n");
    let chained = format!("val {name}: B = f(1).g\n");
    let parameter = format!("class A(\n    val {name}: B = f(1),\n    val b: C\n)\n");
    assert_cases(&[
        ("property-wrapping", &typed, &["1:120"]),
        ("property-wrapping", &called, &["1:120"]),
        ("property-wrapping", &chained, &[]),
        ("parameter-wrapping", &parameter, &["2:120"]),
    ]);
}

#[test]
fn block_bodies_of_one_jump_become_expressions() {
    let rule = "function-expression-body";
    assert_cases(&[
        (rule, "fun f(): Int { return 1 }\n", &["1:14"]),
        (rule, "fun f() { throw A() }\n", &["1:9"]),
        (rule, "fun f() { return }\n", &[]),
        (rule, "fun f(): Int { return a { return@a 1 } }\n", &[]),
        (rule, "fun f(): Int {\n    return 1 // c\n}\n", &[]),
        (rule, "fun f(): Int {\n    g()\n    return 1\n}\n", &[]),
    ]);
}

#[test]
fn modifiers_have_an_order() {
    let rule = "modifier-order";
    assert_cases(&[
        (rule, "final private class A\n", &["1:1"]),
        (rule, "private @A class B\n", &["1:1"]),
        (rule, "@A private suspend inline fun f() = 1\n", &[]),
        (rule, "val a = data\nprivate val open = a\n", &[]),
        (rule, "import a.*\nfinal private val b = 1\n", &["2:1"]),
    ]);
    let found = lint_ktlint("suspend @A override public fun f() = 1\n");
    assert!(found.iter().any(|found| found.message
        == "Incorrect modifier order (should be \"@Annotation... public override suspend\")"));
}

#[test]
fn needless_unit_and_empty_bodies_go() {
    assert_cases(&[
        ("no-unit-return", "fun f(): Unit { g() }\n", &["1:10"]),
        ("no-unit-return", "fun f(): Unit = g()\n", &[]),
        ("no-empty-class-body", "class A {}\n", &["1:9"]),
        ("no-empty-class-body", "class A { /* c */ }\n", &[]),
        ("no-empty-class-body", "val a = object : B {}\n", &[]),
        (
            "no-empty-class-body",
            "class A {\n    companion object {}\n    val a = 1\n}\n",
            &[],
        ),
    ]);
}

#[test]
fn comments_stay_out_of_elements() {
    assert_cases(&[
        (
            "type-argument-comment",
            "val a: A<out /* c */ B, C>\n",
            &["1:14"],
        ),
        (
            "type-argument-comment",
            "val a = b < c /* c */ && d > e\n",
            &[],
        ),
        ("type-parameter-comment", "class A<B /* c */>\n", &["1:11"]),
        (
            "type-parameter-comment",
            "class A<\n    // c\n    B\n>\n",
            &[],
        ),
        (
            "value-argument-comment",
            "val a = f(b /* c */ = 1)\n",
            &["1:13"],
        ),
        (
            "value-argument-comment",
            "val a = f(1 /* c */, /* c */ 2)\n",
            &[],
        ),
        (
            "value-parameter-comment",
            "class A(val a /* c */: Int)\n",
            &["1:15"],
        ),
        (
            "value-parameter-comment",
            "class A(\n    /** c */\n    val a: Int\n)\n",
            &[],
        ),
    ]);
}

#[test]
fn a_context_has_its_own_line() {
    let receivers = "context-receiver-wrapping";
    let parameters = "context-receiver-list-wrapping";
    assert_cases(&[
        (receivers, "context(A) fun f() = 1\n", &["1:12"]),
        (receivers, "context(A)\nfun f() = 1\n", &[]),
        (parameters, "context(a: A) fun f() = 1\n", &["1:15"]),
        (parameters, "context(A) fun f() = 1\n", &[]),
        (receivers, "fun f(a: context(A) () -> Unit) = 1\n", &[]),
    ]);
}
