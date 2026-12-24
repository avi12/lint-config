//! ktlint's wrapping rules: each expectation is what the ktlint 1.8.0 jar prints for the same text.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::lint_ktlint;

/// Fails unless `rule` finds exactly `expected` in `text`, each written as `line:column message`.
fn assert_finds(rule: &str, text: &str, expected: &[&str]) {
    let mut found: Vec<_> = lint_ktlint(text)
        .into_iter()
        .filter(|found| found.rule == rule)
        .map(|found| (found.line, found.column, found.message))
        .collect();
    found.sort();
    let found: Vec<_> = found
        .into_iter()
        .map(|(line, column, message)| format!("{line}:{column} {message}"))
        .collect();
    assert_eq!(found, expected, "{text}");
}

#[test]
fn a_multiline_brace_body_starts_on_its_own_line() {
    assert_finds(
        "wrapping",
        "val a = foo { bar()\n}\n",
        &[r#"1:14 Missing newline after "{""#],
    );
}

#[test]
fn a_value_that_spans_lines_stands_apart() {
    assert_finds(
        "wrapping",
        "val a = foo(1, bar(\n  2\n), 3)\n",
        &[
            r#"1:13 Missing newline after "(""#,
            r#"1:15 Missing newline after ",""#,
            r#"3:3 Missing newline after ",""#,
            r#"3:4 Missing newline before ")""#,
        ],
    );
}

#[test]
fn several_super_types_stand_on_lines_of_their_own() {
    assert_finds(
        "wrapping",
        "class A : B, C,\n  D {\n  val x = 1\n}\n",
        &[
            r#"1:10 Missing newline after ":""#,
            r#"1:13 Missing newline after ",""#,
        ],
    );
}

#[test]
fn one_wrapped_argument_wraps_them_all() {
    assert_finds(
        "argument-list-wrapping",
        "val a = foo(1,\n  2)\n",
        &[
            "1:13 Argument should be on a separate line (unless all arguments can fit a single line)",
            r#"2:4 Missing newline before ")""#,
        ],
    );
}

#[test]
fn a_line_that_is_too_long_wraps_its_arguments() {
    assert_finds(
        "argument-list-wrapping",
        &format!("val a = foo({}, {})\n", "x".repeat(60), "y".repeat(60)),
        &[
            "1:13 Argument should be on a separate line (unless all arguments can fit a single line)",
            "1:75 Argument should be on a separate line (unless all arguments can fit a single line)",
            r#"1:135 Missing newline before ")""#,
        ],
    );
}

#[test]
fn a_line_break_in_a_lambda_does_not_count() {
    assert_finds(
        "argument-list-wrapping",
        "val a = foo(1, { b ->\n  b\n})\n",
        &[],
    );
}

#[test]
fn a_value_of_several_lines_starts_on_a_new_one() {
    assert_finds(
        "multiline-expression-wrapping",
        "val a = foo(
  1
)
val b =
  foo(
    1
  )
",
        &["1:9 A multiline expression should start on a new line"],
    );
}

#[test]
fn an_operand_at_the_same_place_is_reported_once() {
    assert_finds(
        "multiline-expression-wrapping",
        "val a = b?.c {\n  it\n} ?: d\n",
        &["1:9 A multiline expression should start on a new line"],
    );
}

#[test]
fn a_block_and_a_second_statement_take_their_own_lines() {
    assert_finds(
        "statement-wrapping",
        "fun f() { a()\n  b(); c()\n}\n",
        &[
            "1:11 Missing newline after '{'",
            "2:7 Missing newline after ';'",
        ],
    );
}

#[test]
fn operators_stay_at_the_right_end_of_a_line() {
    assert_finds(
        "chain-wrapping",
        "val a = b.
  c() ?:
  d
val e = f
  && g
",
        &[
            r#"1:10 Line must not end with ".""#,
            r#"2:7 Line must not end with "?:""#,
            r#"5:3 Line must not begin with "&&""#,
        ],
    );
}

#[test]
fn a_chain_breaks_before_every_call_or_none() {
    assert_finds(
        "chain-method-continuation",
        "val a = b.c()\n  .d()\n  .e().f()\n",
        &[
            "1:10 Expected newline before '.'",
            "3:7 Expected newline before '.'",
        ],
    );
}

#[test]
fn a_long_line_breaks_a_chain_behind_an_operator() {
    assert_finds(
        "chain-method-continuation",
        &format!(
            "val a = {} || !project.first<T>().second().third().fourth(12345)\n",
            "x".repeat(60)
        ),
        &[
            "1:81 Expected newline before '.'",
            "1:92 Expected newline before '.'",
            "1:101 Expected newline before '.'",
            "1:109 Expected newline before '.'",
        ],
    );
}

#[test]
fn a_line_that_is_too_long_breaks_at_the_operator() {
    assert_finds(
        "binary-expression-wrapping",
        &format!("val a = {} && {}\n", "x".repeat(60), "y".repeat(60)),
        &[
            "1:9 Line is exceeding max line length. Break line between assignment and expression",
            "1:72 Line is exceeding max line length. Break line after '&&' in binary expression",
        ],
    );
}

#[test]
fn parameters_and_body_are_laid_out_alike() {
    assert_finds(
        "function-literal",
        "val a = b { c, d -> e\n  f\n}\nval g = { -> h }\n",
        &[
            "1:19 Newline expected after arrow",
            "4:11 Arrow is redundant when parameter list is empty",
        ],
    );
}

#[test]
fn entries_that_span_lines_each_take_one() {
    assert_finds(
        "enum-wrapping",
        "enum class A { B, C\n}\nenum class D { E, F }\n",
        &[
            "1:16 Enum entry should start on a separate line",
            "1:19 Enum entry should start on a separate line",
        ],
    );
}

#[test]
fn branches_of_an_if_that_spans_lines_start_new_ones() {
    assert_finds(
        "if-else-wrapping",
        "fun f() {\n  if (a) b() else if (c) d() else e()\n  if (a) { b() } else c()\n}\n",
        &[
            "2:10 Expected a newline",
            "2:14 Expected a newline",
            "2:26 Expected a newline",
            "2:30 Expected a newline",
            "2:35 Expected a newline",
            "3:10 A single line if-statement should be kept simple. The 'THEN' may not be wrapped in a block.",
        ],
    );
}

#[test]
fn all_branches_have_braces_or_none() {
    assert_finds(
        "if-else-bracing",
        "fun f() {
  if (a) {
    b()
  } else c()
}
",
        &[
            "4:10 All branches of the if statement should be wrapped between braces if at least one branch is wrapped between braces",
        ],
    );
}

#[test]
fn a_branch_on_a_line_of_its_own_needs_braces() {
    assert_finds(
        "multiline-if-else",
        "fun f() {
  if (a)
    b()
  else
    c()
}
",
        &["3:5 Missing { ... }", "5:5 Missing { ... }"],
    );
}

#[test]
fn a_loop_body_on_a_line_of_its_own_needs_braces() {
    assert_finds(
        "multiline-loop",
        "fun f() {
  for (a in b)
    c()
  while (d) e()
  do
    g()
  while (h)
}
",
        &["3:5 Missing { ... }", "6:5 Missing { ... }"],
    );
}

#[test]
fn entries_of_a_when_have_braces_or_none() {
    assert_finds(
        "when-entry-bracing",
        "val a = when (b) {\n  1 -> { c() }\n  2 -> d()\n}\n",
        &[
            "3:8 Body of when entry should be surrounded by braces if any when entry body is surrounded by braces or has a multiline body",
        ],
    );
}

#[test]
fn else_and_its_branch_share_a_line() {
    assert_finds(
        "no-line-break-after-else",
        "fun f() {
  if (a) {
    b()
  } else
  {
    c()
  }
}
",
        &[r#"5:1 Unexpected line break after "else""#],
    );
}

#[test]
fn the_equals_sign_stays_with_the_name() {
    assert_finds(
        "no-line-break-before-assignment",
        "val a\n  = 1\nfun b()\n  = 2\n",
        &[
            "1:6 Line break before assignment is not allowed",
            "3:8 Line break before assignment is not allowed",
        ],
    );
}

#[test]
fn an_annotation_with_an_argument_stands_alone() {
    assert_finds(
        "annotation",
        r#"class A {
  @B("c") val d = 1
  @E @F val g = 1
  @H val i = 1
}
"#,
        &[
            "2:10 Expected newline after last annotation",
            "3:8 Expected newline after last annotation",
        ],
    );
}

#[test]
fn and_mixed_with_or_needs_parentheses() {
    assert_finds(
        "mixed-condition-operators",
        "val a = b && c || d\nval e = (b && c) || d\n",
        &[
            "1:9 A condition with mixed usage of '&&' and '||' is hard to read. Use parenthesis to clarify the (sub)condition.",
        ],
    );
}

#[test]
fn a_raw_string_that_is_trimmed_opens_on_a_new_line() {
    assert_finds(
        "string-template-indent",
        r#"val a = """
  b
  """.trimIndent()
"#,
        &[
            "1:9 Expected newline before multiline string template",
            "2:3 Unexpected indent of raw string literal",
            "3:3 Unexpected indent of raw string literal",
        ],
    );
}

#[test]
fn a_block_comment_stands_alone() {
    assert_finds(
        "comment-wrapping",
        "val a = /* b */ 1\n/* c */ val d = 1\nval e = 1 /* f */\n",
        &[
            "1:9 A block comment in between other elements on the same line is disallowed",
            "2:9 A block comment may not be followed by any other element on that same line",
        ],
    );
}

#[test]
fn a_doc_comment_stands_alone() {
    assert_finds(
        "kdoc-wrapping",
        "/** a */ val b = 1\n",
        &["1:9 A KDoc comment may not be followed by any other element on that same line"],
    );
}
