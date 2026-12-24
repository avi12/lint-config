//! The inline ktlint family: every rule reports where ktlint 1.8.0 does (the places below are the jar's), and says
//! nothing about the same code written as ktlint wants it.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::lint_ktlint;

/// The `line:column` of every finding of `rule` on `text`, in order.
fn places(rule: &str, text: &str) -> Vec<String> {
    let mut found: Vec<(usize, usize)> = lint_ktlint(text)
        .iter()
        .filter(|found| found.rule == rule)
        .map(|found| (found.line, found.column))
        .collect();
    found.sort_unstable();
    found
        .iter()
        .map(|(line, column)| format!("{line}:{column}"))
        .collect()
}

/// A rule, a snippet that breaks it and the places it reports.
type Case = (&'static str, &'static str, &'static [&'static str]);

fn assert_cases(cases: &[Case]) {
    for (rule, text, expected) in cases {
        assert_eq!(places(rule, text), *expected, "{rule} on {text:?}");
    }
}

/// Every rule of the family.
const RULES: [&str; 29] = [
    "annotation-spacing",
    "colon-spacing",
    "comma-spacing",
    "comment-spacing",
    "curly-spacing",
    "dot-spacing",
    "double-colon-spacing",
    "fun-keyword-spacing",
    "function-return-type-spacing",
    "function-start-of-body-spacing",
    "function-type-modifier-spacing",
    "function-type-reference-spacing",
    "keyword-spacing",
    "modifier-list-spacing",
    "nullable-type-spacing",
    "op-spacing",
    "parameter-list-spacing",
    "paren-spacing",
    "range-spacing",
    "spacing-around-angle-brackets",
    "spacing-between-function-name-and-opening-parenthesis",
    "square-brackets-spacing",
    "string-template",
    "then-spacing",
    "try-catch-finally-spacing",
    "type-argument-list-spacing",
    "type-parameter-list-spacing",
    "unary-op-spacing",
    "unnecessary-parentheses-before-trailing-lambda",
];

#[test]
fn brackets() {
    assert_cases(&[
        ("paren-spacing", "val a = foo( \"x\" )\n", &["1:13", "1:17"]),
        ("paren-spacing", "val a = foo( )\n", &["1:13"]),
        ("paren-spacing", "val a = foo (b)\n", &["1:12"]),
        ("paren-spacing", "class A : Bar (1)\n", &["1:14"]),
        ("paren-spacing", "fun f(a: Int\n) = 1\n", &["1:13"]),
        ("curly-spacing", "val a = foo{ 1 }\n", &["1:12"]),
        ("curly-spacing", "val a = foo({1})\n", &["1:14", "1:15"]),
        ("curly-spacing", "val a = foo( { 1 } )\n", &["1:14", "1:18"]),
        ("curly-spacing", "fun f()\n{\n}\n", &["2:1"]),
        (
            "square-brackets-spacing",
            "val a = b [ 0 ]\n",
            &["1:11", "1:14"],
        ),
    ]);
}

#[test]
fn separators() {
    assert_cases(&[
        ("colon-spacing", "class A:B\n", &["1:8"]),
        ("colon-spacing", "val a :Int = 1\n", &["1:7", "1:8"]),
        (
            "colon-spacing",
            "fun <T> f() where T:Any, T : B = 1\n",
            &["1:20"],
        ),
        ("colon-spacing", "@get: Foo\nval a = 1\n", &["1:5"]),
        ("comma-spacing", "val a = foo(1 ,2)\n", &["1:14", "1:16"]),
        ("dot-spacing", "val a = b .c. d\n", &["1:10", "1:14"]),
        ("double-colon-spacing", "val a = Foo ::bar\n", &["1:12"]),
        ("double-colon-spacing", "val a = Foo:: class\n", &["1:14"]),
        (
            "double-colon-spacing",
            "val a = foo(b,  ::bar)\n",
            &["1:15"],
        ),
        ("range-spacing", "val a = 1 .. 2\n", &["1:11"]),
        ("range-spacing", "val a = 1..< 2\n", &["1:13"]),
    ]);
}

#[test]
fn operators() {
    assert_cases(&[
        ("op-spacing", "val a=1\n", &["1:6"]),
        ("op-spacing", "val a = b -1\n", &["1:12"]),
        ("op-spacing", "val a = b- 1\n", &["1:10"]),
        ("op-spacing", "val a = b shl(2)\n", &["1:14"]),
        (
            "op-spacing",
            "val a = b<c&&d>e\n",
            &["1:10", "1:12", "1:15"],
        ),
        ("op-spacing", "fun <T> run(a: T) = a\n", &[]),
        ("unary-op-spacing", "val a = ! b\n", &["1:10"]),
        ("unary-op-spacing", "val a = b !!\n", &["1:10"]),
        ("nullable-type-spacing", "val a: Int ? = 1\n", &["1:11"]),
        ("nullable-type-spacing", "fun String ?.f() = 1\n", &["1:11"]),
    ]);
}

#[test]
fn functions_and_parameters() {
    assert_cases(&[
        ("fun-keyword-spacing", "fun  f() = 1\n", &["1:4"]),
        (
            "function-return-type-spacing",
            "fun f() :Int = 1\n",
            &["1:8", "1:9"],
        ),
        (
            "function-return-type-spacing",
            "fun f():\n  Int = 1\n",
            &["1:8"],
        ),
        ("function-start-of-body-spacing", "fun f(){\n}\n", &["1:8"]),
        (
            "function-start-of-body-spacing",
            "fun f()=  1\n",
            &["1:8", "1:8"],
        ),
        (
            "function-type-reference-spacing",
            "fun List<Int> .f () = 1\n",
            &["1:14", "1:17"],
        ),
        (
            "spacing-between-function-name-and-opening-parenthesis",
            "fun f () = 1\n",
            &["1:6"],
        ),
        (
            "parameter-list-spacing",
            "fun f( a :Int,b: Int ) = 1\n",
            &["1:7", "1:9", "1:10", "1:14", "1:21"],
        ),
        (
            "parameter-list-spacing",
            "val a: (Int ,  B) -> Unit = b\n",
            &["1:12", "1:14"],
        ),
        (
            "parameter-list-spacing",
            "val a = { x:Int, y: Int -> x }\n",
            &["1:12"],
        ),
        (
            "parameter-list-spacing",
            "fun f( /* c */ a: Int) = 1\n",
            &[],
        ),
    ]);
}

#[test]
fn type_lists() {
    assert_cases(&[
        (
            "spacing-around-angle-brackets",
            "val a: List < Int > = b\n",
            &["1:12", "1:14", "1:18"],
        ),
        (
            "type-argument-list-spacing",
            "val a = foo <Int > (1)\n",
            &["1:12", "1:17", "1:19"],
        ),
        (
            "type-argument-list-spacing",
            "val a = foo<Int> (1) { 2 }\n",
            &[],
        ),
        (
            "type-parameter-list-spacing",
            "class A <T >  {\n}\n",
            &["1:8", "1:11", "1:13"],
        ),
        (
            "type-parameter-list-spacing",
            "fun<T>  f() = 1\n",
            &["1:4", "1:7"],
        ),
    ]);
}

#[test]
fn control_structures() {
    let try_text = "fun f() {\n  try { a() }\n  catch(e: E) {\n    b()\n  }\n}\n";
    let if_text = "fun f() {\n  if(a)b() else{\n    c()\n  }\n}\n";
    let else_text = "fun f() {\n  if (a) {\n    b()\n  }\n  else {\n    c()\n  }\n}\n";
    assert_cases(&[
        ("keyword-spacing", if_text, &["2:5", "2:16"]),
        ("then-spacing", if_text, &["2:8"]),
        ("keyword-spacing", else_text, &["5:3"]),
        ("keyword-spacing", try_text, &["3:3", "3:8"]),
        (
            "try-catch-finally-spacing",
            try_text,
            &["2:8", "2:13", "3:3"],
        ),
        ("keyword-spacing", "val a: Int\n  get () = 1\n", &["2:3"]),
    ]);
}

#[test]
fn modifiers_and_comments() {
    assert_cases(&[
        (
            "modifier-list-spacing",
            "@Foo  private  val a = 1\n",
            &["1:5", "1:14"],
        ),
        ("modifier-list-spacing", "val a = data\n\nval b = 1\n", &[]),
        ("annotation-spacing", "@Foo\n\nval a = 1\n", &["1:5"]),
        ("annotation-spacing", "@Foo\n// c\nval a = 1\n", &["1:5"]),
        ("annotation-spacing", "@Foo // c\nval a = 1\n", &[]),
        (
            "function-type-modifier-spacing",
            "val a: suspend() -> Unit = b\n",
            &["1:15"],
        ),
        ("comment-spacing", "//a\nval a = 1// b\n", &["1:1", "2:10"]),
        (
            "comment-spacing",
            "//region a\n//noinspection b\n//\nval a = 1\n",
            &[],
        ),
    ]);
}

#[test]
fn templates_and_calls() {
    let name = "unnecessary-parentheses-before-trailing-lambda";
    assert_cases(&[
        (
            "string-template",
            "val a = \"x ${b} ${c}d ${this}\"\n",
            &["1:12", "1:23"],
        ),
        (
            "string-template",
            "val a = \"${b.c.toString()} ${b + c.toString()}\"\n",
            &["1:15"],
        ),
        ("string-template", "val a = $$\"\"\"${b} $${c}\"\"\"\n", &[]),
        (name, "val a = foo() { 1 }\n", &["1:12"]),
        (name, "val a = foo()() { 1 }\n", &[]),
        (name, "fun foo() {\n}\n", &[]),
    ]);
}

#[test]
fn accepts_well_spaced_code() {
    let text = r#"@file:Suppress("x")

package a

sealed interface Shape<out T : Any> {
  val name: String?
}

@Foo
class Box<T> private constructor(private val x: Int, @Bar val y: List<T>) : Base<T>(x), Shape<T> by x {
  var size: Int = -1
    private set(value) {
      field = value
    }

  init {
    size = x
  }

  constructor(x: Int) : this(x, listOf())

  operator fun <S : T> get(i: Int): (S) -> Unit = { s -> println(s) }

  suspend fun String?.run(vararg more: Int, then: suspend () -> Unit = {}) where T : Any {
    val (first, second) = a to b
    if (a < b && c > d) return else foo(*more, x = 1)
    for (i in 0 until 10 step 2) {
      a[i] = i - 1
    }
    val kind = when (x) {
      1, 2 -> "one $first ${first.name}"
      is Foo<*> -> a as? Foo ?: -b
      else -> {
        a++
      }
    }
    try {
      list.map { it.x!!.y }.forEach(::println)
    } catch (e: Exception) {
      return@run
    } finally {
      foo(String::class.java, { 1 })
    }
  }
}
"#;
    for source in [text.to_owned(), text.replace('\n', "\r\n")] {
        let mut found = lint_ktlint(&source);
        found.retain(|finding| RULES.contains(&finding.rule));
        assert_eq!(found, Vec::new());
    }
}

#[test]
fn survives_unfinished_code() {
    for text in [
        "",
        "(",
        "}",
        "<",
        "@",
        "::",
        "\"${",
        "\"\"\"$",
        "class",
        "fun <",
        "fun (",
        "val (",
        "a.",
        "@file:",
        "/*",
        "'",
        "`",
        "{ a,",
        "class A :",
        "if (",
        "x?.",
        "return@",
        "é<é>(é",
        "class A by",
        "fun f(a: Int, @",
        "typealias A<",
        "{ (a, b",
        "$$",
        "try { } catch (",
    ] {
        lint_ktlint(text);
    }
}
