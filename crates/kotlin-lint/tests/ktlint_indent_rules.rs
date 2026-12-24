//! ktlint's `indent`: each expectation is what the ktlint 1.8.0 jar prints for the same text at two spaces.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use kotlin_lint::config::{Config, EditorConfig};
use kotlin_lint::rules::{self, Report};
use kotlin_lint::source::SourceFile;
use support::lint_at;

fn config(extra: &str) -> Config {
    Config {
        editorconfig: EditorConfig::parse(&format!("[*]\nindent_size = 2\n{extra}")),
        ..Config::default()
    }
}

/// The findings on `text` as `line: message`.
fn indents_at(path: &str, text: &str, extra: &str) -> Vec<String> {
    lint_at(path, text, &config(extra))
        .into_iter()
        .filter(|found| found.rule == "indent")
        .map(|found| format!("{}: {}", found.line, found.message))
        .collect()
}

fn indents(text: &str) -> Vec<String> {
    indents_at("A.kt", text, "")
}

fn wrong(line: usize, actual: usize, expected: usize) -> String {
    format!("{line}: Unexpected indentation ({actual}) (should be {expected})")
}

/// Fails unless `text` is clean and, with every line moved to the margin, each indented line is found again.
fn assert_layout(text: &str) {
    assert_eq!(indents(text), Vec::<String>::new(), "{text}");
    let flat: String = text
        .lines()
        .flat_map(|line| [line.trim_start(), "\n"])
        .collect();
    let expected: Vec<String> = text
        .lines()
        .zip(1..)
        .map(|(line, number)| (number, line.len() - line.trim_start().len()))
        .filter(|(_, indent)| *indent > 0)
        .map(|(number, indent)| wrong(number, 0, indent))
        .collect();
    assert_eq!(indents(&flat), expected, "{flat}");
}

#[test]
fn control_flow() {
    assert_layout(
        "fun f() {
  if (a &&
    b
  ) {
    c()
  } else if (d)
    e()
  else {
    g()
  }
  try {
    a()
  } catch (e: Exception) {
    b()
  } finally {
    c()
  }
  val x = when (a) {
    is B,
    is C ->
      d
    else -> {
      e
    }
  }
}
",
    );
}

#[test]
fn chains_operators_and_calls() {
    assert_layout(
        "fun f() {
  val x = a
    .b(
      c,
      d = {
        e
      }
    )
    ?.f { g ->
      h
    }
    ?: i
      .j()
  val y =
    a +
      b *
      c
  val z = a as
    B
  foo[
    1
  ]++
}
",
    );
}

#[test]
fn declarations() {
    assert_layout(
        "@A(
  1
)
class B<
  T
>(
  val a: Int,
  @C
  val b: Map<
    Int,
    Int
  > =
    c
) : D(
    a
  ),
  E {
  constructor(
    a: Int
  ) : this(
    a
  )

  val x: Int
    get() =
      1

  val y by lazy {
    2
  }
}

fun <T> T.f(
  a: Int
): Int =
  1
",
    );
}

#[test]
fn a_constructor_that_calls_none_ends_before_the_next_member() {
    assert_eq!(
        indents("class A {\n  @B\n  constructor(b: Int)\n\n  var x: Int\n    get() = 1\n}\n"),
        Vec::<String>::new()
    );
}

#[test]
fn constraints_line_up_after_where() {
    let text = "fun <T> T.f(): Int\n  where T : A,\n        T : B =\n  1\n";
    assert_eq!(indents(text), Vec::<String>::new());
    assert_eq!(
        indents("fun <T> T.f(): Int\n  where T : A,\n    T : B = 1\n"),
        [wrong(3, 4, 8)]
    );
}

#[test]
fn the_parenthesis_after_the_condition_of_a_loop_is_indented_with_it() {
    assert_eq!(
        indents("fun f() {\n  while (\n    a\n  )\n    b()\n}\n"),
        [wrong(4, 2, 4)]
    );
}

#[test]
fn super_types_after_by_do_not_take_the_body_as_a_lambda() {
    assert_layout("class A(\n  b: B\n) : B by b {\n  val x = 1\n}\n");
}

#[test]
fn lambda_parameters_line_up_with_the_first() {
    assert_eq!(
        indents("fun f() {\n  foo { a,\n    b ->\n    c\n  }\n}\n"),
        [wrong(3, 4, 8)]
    );
}

#[test]
fn comments() {
    assert_eq!(
        indents(
            "/**\n* a\n   b\n\n */\nclass A {\n// free at the margin\n   // not here\n   /* free,\n of many lines */\n}\n"
        ),
        [wrong(3, 3, 1), wrong(8, 3, 2)]
    );
}

#[test]
fn closing_quotes_of_trimmed_strings() {
    let quotes = "Unexpected indent of multiline string closing quotes";
    let text = "val a = \"\"\"\n  b\n  \"\"\".trimIndent()\nval c = \"\"\"\n  d\n    \"\"\"\n";
    assert_eq!(indents(text), [format!("3: {quotes}")]);
    let mixed = "val a = \"\"\"\n\t b\n\"\"\".trimMargin()\n";
    assert_eq!(
        indents(mixed),
        ["1: Indentation of multiline string should not contain both tab(s) and space(s)"]
    );
}

#[test]
fn tabs() {
    assert_eq!(
        indents("fun f() {\n\ta()\n}\n"),
        ["2: Unexpected tab character(s)".to_owned(), wrong(2, 1, 2)]
    );
    let tabbed = indents_at("A.kt", "fun f() {\n\ta()\n}\n", "indent_style = tab\n");
    assert_eq!(tabbed, Vec::<String>::new());
}

#[test]
fn arrows_on_their_own_line_follow_the_config() {
    let text = "val a =\n  when (b) {\n    1\n      -> c\n  }\n";
    assert_eq!(indents(text), [wrong(4, 6, 4)]);
    let indented = indents_at(
        "A.kt",
        text,
        "ij_kotlin_indent_before_arrow_on_new_line = true\n",
    );
    assert!(indented.is_empty(), "{indented:?}");
}

#[test]
fn a_file_that_is_not_kotlin_has_no_findings() {
    assert_eq!(indents("fun f( {\n      a\n"), Vec::<String>::new());
}

#[test]
fn scripts_and_line_endings() {
    let text = "plugins {\r\nid(\"a\")\r\n}\r\nval x = 1; foo(\r\n1\r\n)\r\n";
    assert_eq!(
        indents_at("build.gradle.kts", text, ""),
        [wrong(2, 0, 2), wrong(5, 0, 2)]
    );
}

/// The findings of `indent` alone on `text`, on a stack that holds the shared parse too.
fn indents_alone(text: String) -> usize {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            let config = config("");
            let file = SourceFile::parse("A.kt".to_owned(), text).expect("parses");
            let mut found = Vec::new();
            for rule in rules::all(&config) {
                if rule.id() == "indent" {
                    rule.check(
                        &file,
                        &mut Report::new(&file, rule.as_ref(), &config, &mut found),
                    );
                }
            }
            found.len()
        })
        .expect("starts")
        .join()
        .expect("ends")
}

#[test]
fn deep_nesting_ends() {
    let depth = 1000;
    let (open, close) = ("(".repeat(depth), ")".repeat(depth));
    assert_eq!(indents_alone(format!("val a = {open}1{close}\n")), 0);
    assert_eq!(indents_alone(format!("val a = b < {open}1{close}\n")), 0);
}
