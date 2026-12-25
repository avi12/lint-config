//! The ktlint rules that read the compiler's own shape of a file, at the places ktlint 1.8.0 reports.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use kotlin_lint::config::Config;
use support::{lint_at, lint_ktlint};

/// A rule, a text and the lines and columns the rule reports in it.
type Case<'t> = (&'static str, &'t str, &'t [(usize, usize)]);

fn check(cases: &[Case<'_>]) {
    for (rule, text, expected) in cases {
        let places: Vec<(usize, usize)> = lint_ktlint(text)
            .iter()
            .filter(|finding| finding.rule == *rule)
            .map(|finding| (finding.line, finding.column))
            .collect();
        assert_eq!(places, *expected, "{rule} in\n{text}");
    }
}

#[test]
fn suppressions_of_ktlint_rules() {
    check(&[
        (
            "op-spacing",
            "@Suppress(\"ktlint:standard:op-spacing\")\nval a=1\nval b=1\n",
            &[(3, 6)],
        ),
        ("op-spacing", "@file:Suppress(\"ktlint\")\n\nval a=1\n", &[]),
        (
            "op-spacing",
            "fun f() {\n  @Suppress(\"ktlint:standard:op-spacing\")\n  a=1\n  b=2\n}\n",
            &[(4, 4)],
        ),
        (
            "enum-entry-name-case",
            "@Suppress(\"EnumEntryName\")\nenum class E { a }\n\nenum class F { b }\n",
            &[(4, 16)],
        ),
        (
            "no-unused-imports",
            "@file:Suppress(\"ktlint\")\n\nimport a.b\n",
            &[(3, 1)],
        ),
    ]);
}

#[test]
fn columns_count_utf_16_units() {
    check(&[
        ("op-spacing", "val a = \"😀😀\" ; val b=1\n", &[(1, 23)]),
        (
            "max-line-length",
            &format!("val a = foo({})\n", "\"😀\", ".repeat(18)),
            &[(1, 122)],
        ),
    ]);
}

#[test]
fn operators_between_operands() {
    check(&[
        (
            "op-spacing",
            "val a = b*c\nval d = -1\nval e = foo<A>(*b)\nval f = X::class to Y(1)\nval g = 1 +2\nval h = 1+ 2\nval i = a ?:b\n",
            &[(1, 10), (5, 12), (6, 10), (7, 13)],
        ),
        (
            "op-spacing",
            "val f: (Int)-> Unit = {}\nfun g(a: Int=1) = a\n",
            &[(1, 13), (2, 13)],
        ),
        (
            "unary-op-spacing",
            "val a = - 1\nval b = !  c\nval d = 1\nval e = if (d) {\n  1\n} else {\n  2\n} - d\nval f = g ++\n",
            &[(1, 10), (2, 10), (9, 10)],
        ),
    ]);
}

#[test]
fn round_brackets() {
    check(&[
        (
            "paren-spacing",
            "val a = (\n  b\n    xor (c)\n)\nval d = foo (1)\nval e = foo( 1 )\nval f = ( 1)\nfun g ( ) = 1\nval h = foo(\n)\nclass I : J (1)\n",
            &[
                (5, 12),
                (6, 13),
                (6, 15),
                (7, 10),
                (8, 7),
                (9, 13),
                (11, 12),
            ],
        ),
        (
            "paren-spacing",
            "fun f() = foo(\n  1)\nfun g() = foo(1\n)\nval h: (Int ) -> Unit = {}\nval i = Runnable { ({ foo() })() }\n",
            &[(1, 15), (3, 16), (5, 12)],
        ),
    ]);
}

#[test]
fn modifiers() {
    check(&[
        (
            "modifier-list-spacing",
            "private  fun a() = 1\nprivate /* a */  inline fun b() = 1\n@A\n\nfun c() = 1\n@A  fun d() = 1\n",
            &[(1, 8), (2, 16), (3, 3), (6, 3)],
        ),
        (
            "modifier-list-spacing",
            "context(A) fun a() = 1\ncontext(A)\nfun b() = 1\n",
            &[(1, 11)],
        ),
    ]);
}

#[test]
fn brackets_before_a_lambda() {
    check(&[(
        "unnecessary-parentheses-before-trailing-lambda",
        "val a = b() { 1 }\nval c = b()() { 1 }\nval d = b(/* e */) { 1 }\nval f = b()\n{ 1 }\nval g = b(1) { 1 }\n",
        &[(1, 10), (4, 10)],
    )]);
}

#[test]
fn semicolons() {
    check(&[
        (
            "no-semi",
            "enum class E(val a: Int) {\n  A(1), /** d */ B(2), // x\n  // y\n  C(3);\n\n  fun c() = 1;\n}\n",
            &[(6, 14)],
        ),
        (
            "no-semi",
            "enum class E {\n  ;\n\n  fun c() = 1\n}\n\nenum class F { A; }\n",
            &[],
        ),
        (
            "no-semi",
            "fun f() {\n  while (a);\n  for (b in c);\n  if (d);\n  foo();\n  { 1 }\n  foo();bar()\n  foo(); bar()\n}\n\nclass A {\n  companion object;\n\n  val b = 1;\n}\n",
            &[(7, 9), (14, 12)],
        ),
    ]);
}

#[test]
fn names() {
    check(&[
        (
            "property-naming",
            "class A {\n  companion object {\n    val Foo = 1\n    val BAR by lazy { 1 }\n  }\n\n  val Baz = 1\n  val _q = 1\n  val Qux get() = 1\n  val `in` = 1\n}\n\nconst val foo = 1\nconst val serialVersionUID = 1\nvar Top = 1\nval Free = 1\n",
            &[(7, 7), (13, 11), (15, 5)],
        ),
        (
            "function-naming",
            "fun Foo() = Foo(1)\nfun Bar(): Bar = x\nfun Baz() = 1\n",
            &[(3, 5)],
        ),
        (
            "function-naming",
            "import org.junit.Test\n\nfun `a b`() = 1\nfun a_b() = 1\nfun Baz() = 1\n",
            &[(5, 5)],
        ),
        (
            "class-naming",
            "class foo\nobject Bar_baz\nclass `a b`\n",
            &[(1, 7), (2, 8), (3, 7)],
        ),
        (
            "class-naming",
            "import org.junit.jupiter.api.Test\n\nclass `a b`\nclass foo\n",
            &[(4, 7)],
        ),
    ]);
}

#[test]
fn long_lines() {
    check(&[
        ("max-line-length", &"// <a>\nval a = 1 // <a>\n/* <a> */\nval b = \"<a>\"\nval c =\n  \"<a>\"\nval d = \"\"\"\n<a>\n$b<c>\n\"\"\"\n"
.replace("<a>", &"a".repeat(130))
.replace("<c>", &"c".repeat(130)), &[(2, 121), (4, 121)]),
    ]);
}

#[test]
fn line_ends_of_windows() {
    check(&[
        (
            "no-consecutive-blank-lines",
            "class A\r\n\r\n\r\nclass B\r\n",
            &[(3, 1)],
        ),
        (
            "no-empty-first-line-in-class-body",
            "class A {\r\n\r\n  val a = 1\r\n}\r\n",
            &[(2, 1)],
        ),
        (
            "enum-wrapping",
            "enum class A {\r\n  B,\r\n  ;\r\n  fun f() = 1\r\n}\r\n",
            &[(4, 1)],
        ),
    ]);
}

#[test]
fn a_byte_order_mark_is_no_code() {
    check(&[(
        "comment-spacing",
        "\u{feff}// why\nval a = 1// b\n",
        &[(2, 10)],
    )]);
}

#[test]
fn blank_lines_after_the_header_of_a_script_are_left_alone() {
    let text = "package a\n\n\nimport a.b\n\n\nb()\n\n\nb()\n";
    let lines: Vec<usize> = lint_at("a.gradle.kts", text, &Config::default())
        .iter()
        .filter(|finding| finding.rule == "no-consecutive-blank-lines")
        .map(|finding| finding.line)
        .collect();
    assert_eq!(lines, [3, 9]);
}

#[test]
fn files_named_after_their_class() {
    check(&[
        (
            "filename",
            "enum class E { a }\n\nenum class F { b }\n",
            &[],
        ),
        ("filename", "class B\n\nfun B.c() = 1\n", &[(1, 1)]),
        ("filename", "class B\n\nval c = 1\n", &[]),
        ("package-name", "package a.b_c\n", &[(1, 9)]),
    ]);
}

#[test]
fn expression_bodies() {
    check(&[(
        "function-signature",
        "fun f() =\n  foo(\"a\".b())\n    // x\n    .c()\n    // y\n    .d()\n",
        &[],
    )]);
}

#[test]
fn a_file_without_code_is_empty() {
    let cases = [
        ("", true, true),
        ("\n", true, true),
        ("// a\n", true, false),
        ("import a.b\n// c\n", true, false),
        ("// c\nimport a.b\n", true, true),
        ("package a\n", true, true),
        ("/** a */\n", true, false),
    ];
    for (text, is_empty_source, is_empty_script) in cases {
        let is_empty = |path| {
            lint_at(path, text, &Config::default())
                .iter()
                .any(|finding| finding.rule == "no-empty-file")
        };
        assert_eq!(is_empty("A.kt"), is_empty_source, "a source of {text:?}");
        assert_eq!(is_empty("a.kts"), is_empty_script, "a script of {text:?}");
    }
}
