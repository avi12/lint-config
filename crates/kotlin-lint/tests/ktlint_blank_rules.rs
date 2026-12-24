//! The rules about blank lines, comments, names, imports and long lines, at the places ktlint 1.8.0 reports.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use kotlin_lint::config::Config;
use support::{lint_at, lint_ktlint};

/// Where `rule` reports in the file made of `body` after a package line.
fn places(rule: &str, body: &str) -> Vec<(usize, usize)> {
    lint_ktlint(&format!("package a\n\n{body}"))
        .iter()
        .filter(|finding| finding.rule == rule)
        .map(|finding| (finding.line, finding.column))
        .collect()
}

/// Checks each body of `cases` against the places it is flagged at.
fn check(rule: &str, cases: &[(&str, &[(usize, usize)])]) {
    for (body, expected) in cases {
        assert_eq!(places(rule, body), *expected, "{rule} in\n{body}");
    }
}

#[test]
fn a_declaration_has_a_blank_line_before_it() {
    check(
        "blank-line-before-declaration",
        &[
            (
                "class A {\n  val a = 1\n  fun b() = 1\n  // c\n  fun c() = 1\n}\n",
                &[(5, 3), (6, 3)],
            ),
            (
                "class A {\n  // c\n  fun a() = 1\n\n  val b = 1\n  val c = 1\n}\n",
                &[],
            ),
            (
                "fun a() {\n  b()\n  val c = 1\n  val d = fun() = 1\n}\n",
                &[],
            ),
            (
                "fun a() {\n  val c = 1\n  fun d() = 1\n  class E\n}\n",
                &[(5, 3), (6, 3)],
            ),
            ("val a = 1\n@Foo(A.B)\nclass B\n", &[(4, 1)]),
        ],
    );
}

#[test]
fn a_commented_declaration_stands_apart() {
    check(
        "spacing-between-declarations-with-comments",
        &[
            ("val a = 1\n// b\nval b = 1\n", &[(4, 1)]),
            ("val a = 1\n\n// b\nval b = 1\n", &[]),
            ("val a = 1 // a\nval b = 1\n", &[]),
            ("fun f() {\n  val a = 1\n  // b\n  val b = 1\n}\n", &[]),
        ],
    );
}

#[test]
fn an_annotated_declaration_stands_apart() {
    check(
        "spacing-between-declarations-with-annotations",
        &[
            ("val a = 1\n@Foo val b = 1\n", &[(4, 1)]),
            ("val a = 1\n\n@Foo val b = 1\n", &[]),
            ("val a = 1\n@[Foo Bar] val b = 1\n", &[]),
        ],
    );
}

#[test]
fn when_entries_stand_apart_together() {
    check(
        "blank-line-between-when-conditions",
        &[
            (
                "val a =\n  when (b) {\n    1 -> 1\n    2 -> {\n      2\n    }\n    3 -> 3\n  }\n",
                &[(6, 1), (9, 1)],
            ),
            (
                "val a =\n  when (b) {\n    1 -> 1\n\n    2 -> 2\n  }\n",
                &[(6, 1)],
            ),
            (
                "val a =\n  when (b) {\n    1 -> 1\n    // c\n    2 -> 2\n  }\n",
                &[(6, 1)],
            ),
            ("val a =\n  when (b) {\n    1 -> 1\n    2 -> 2\n  }\n", &[]),
        ],
    );
}

#[test]
fn a_list_has_no_blank_lines() {
    check(
        "no-blank-line-in-list",
        &[
            ("val a = b(\n\n  1,\n\n  2\n)\n", &[(4, 1), (6, 1)]),
            ("fun a(\n  b: Int\n\n) = 1\n", &[(5, 1)]),
            ("fun a(\n  b: Int\n) = 1\n", &[]),
            ("class A(\n  /** b */\n\n  val b: Int\n)\n", &[]),
        ],
    );
}

#[test]
fn a_chain_has_no_blank_lines() {
    check(
        "no-blank-lines-in-chained-method-calls",
        &[
            ("val a =\n  b\n    .c()\n\n    .d()\n", &[(6, 1)]),
            ("val a =\n  b\n    ?.c()\n\n    ?.d()\n", &[]),
        ],
    );
}

#[test]
fn comments_of_two_kinds_are_not_stacked() {
    check(
        "no-consecutive-comments",
        &[
            ("// a\n/* b */\nval a = 1\n", &[(4, 1)]),
            ("/** a */\n/** b */\nval a = 1\n", &[(4, 1)]),
            ("/** a */\n\n// b\nval a = 1\n", &[(5, 1)]),
            ("// a\n// b\nval a = 1\n", &[]),
            ("// a\n\n/* b */\nval a = 1\n", &[]),
        ],
    );
}

#[test]
fn a_block_comment_is_not_an_end_of_line_comment() {
    check(
        "no-single-line-block-comment",
        &[
            ("/* a */\nval a = 1 /* b */\n", &[(3, 1), (4, 11)]),
            ("val a = /* b */ 1\n", &[]),
            ("/*\n a\n */\nval a = 1\n", &[]),
        ],
    );
}

#[test]
fn stars_of_a_block_comment_line_up() {
    check(
        "block-comment-initial-star-alignment",
        &[
            ("/*\n   * a\n */\nval a = 1\n", &[(4, 5)]),
            ("/*\n * a\n */\nval a = 1\n", &[]),
        ],
    );
}

#[test]
fn a_kdoc_documents_a_declaration() {
    check(
        "kdoc",
        &[
            ("/** a */\nval a = 1\n", &[]),
            ("/** a */\n\n/** b */\nval a = 1\n", &[(3, 1)]),
            ("fun a() {\n  /** b */\n  b()\n}\n", &[(4, 3)]),
            ("class A(\n  /** b */\n  val b: Int\n)\n", &[]),
            ("val a = b(\"src/**/x\", \"y**/z\")\n", &[]),
        ],
    );
}

#[test]
fn an_enum_entry_is_in_upper_or_pascal_case() {
    check(
        "enum-entry-name-case",
        &[
            ("enum class A {\n  FOO_BAR,\n  FooBar\n}\n", &[]),
            (
                "enum class A {\n  fooBar,\n  Foo_Bar\n}\n",
                &[(4, 3), (5, 3)],
            ),
        ],
    );
}

#[test]
fn a_backing_property_is_private_and_backs_something_public() {
    check(
        "backing-property-naming",
        &[
            ("class A {\n  private val _a = 1\n  val a = _a\n}\n", &[]),
            (
                "class A {\n  private val _a = 1\n\n  fun getA() = _a\n}\n",
                &[],
            ),
            ("class A {\n  val _a = 1\n  val a = _a\n}\n", &[(4, 7)]),
            ("class A {\n  private val _a = 1\n}\n", &[(4, 15)]),
            (
                "class A {\n  private val _a = 1\n  internal val a = _a\n}\n",
                &[(4, 15)],
            ),
        ],
    );
}

#[test]
fn a_file_holds_a_declaration() {
    check(
        "no-empty-file",
        &[("// a\n", &[(1, 1)]), ("val a = 1\n", &[])],
    );
}

#[test]
fn imports_are_sorted_and_stand_together() {
    check(
        "import-ordering",
        &[
            ("import b.B\nimport a.A\n\nval a = A(B())\n", &[(3, 1)]),
            ("import a.A\n\nimport b.B\n\nval a = A(B())\n", &[(3, 1)]),
            (
                "import b.B\nimport java.A\nimport kotlin.C\nimport x.D as A\n\nval a = A(B())\n",
                &[],
            ),
        ],
    );
}

#[test]
fn a_name_the_parser_lost_keeps_its_import() {
    let broken = "import b.B\n\nfun a() {\n  set(c, d(\"\"\"{\"e\":1}\"\"\"))\n  set(c, \"\"\"{\"e\":1}\"\"\")\n  B()\n}\n";
    check("no-unused-imports", &[(broken, &[])]);
}

#[test]
fn a_package_name_has_no_underscore() {
    let flagged = |text: &str| {
        lint_at("A.kt", text, &Config::default())
            .iter()
            .any(|finding| finding.rule == "package-name")
    };
    assert!(flagged("package a.b_c\n\nval a = 1\n"));
    assert!(!flagged("package a.bC\n\nval a = 1\n"));
}

#[test]
fn a_comment_above_the_first_declaration_of_a_script_belongs_to_it() {
    let rule = "blank-line-before-declaration";
    let lines = |path: &str, text: &str| -> Vec<usize> {
        lint_at(path, text, &Config::default())
            .iter()
            .filter(|finding| finding.rule == rule)
            .map(|finding| finding.line)
            .collect()
    };
    assert_eq!(lines("a.kts", "// c\nclass A\n"), [0; 0]);
    assert_eq!(
        lines("a.kts", "import b.C\n\n// c\nclass A : C()\n"),
        [0; 0]
    );
    assert_eq!(lines("a.kts", "import b.C\n// c\nclass A : C()\n"), [2]);
    assert_eq!(lines("a.kts", "package a\nclass A\n"), [2]);
    assert_eq!(lines("a.kts", "val x = 1\nclass A\n"), [2]);
    assert_eq!(lines("a.kts", "println(1)\nval y = 2\nfun g() = 1\n"), [3]);
}
