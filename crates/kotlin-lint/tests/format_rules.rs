//! The format family: each rule fires on a sample and stays quiet on its clean twin.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::lint_ktlint;

fn rule_names(text: &str) -> Vec<&'static str> {
    lint_ktlint(text).iter().map(|found| found.rule).collect()
}

#[test]
fn flags_misordered_and_unused_imports() {
    let names = rule_names("import kotlin.math.max\nimport java.util.Locale\n\nclass A\n");
    assert!(names.contains(&"import-ordering"));
    assert_eq!(
        names
            .iter()
            .filter(|name| **name == "no-unused-imports")
            .count(),
        2
    );
}

#[test]
fn accepts_ordered_used_imports() {
    let text = "import java.util.Locale\nimport kotlin.math.max\n\nval x = max(1, Locale.ROOT.hashCode())\n";
    assert_eq!(rule_names(text), Vec::<&str>::new());
}

#[test]
fn flags_semicolons_and_multi_spaces() {
    let names = rule_names("class A {\n  val x  = 1;\n}\n");
    assert!(names.contains(&"no-semi"));
    assert!(names.contains(&"no-multi-spaces"));
}

#[test]
fn keeps_enum_semicolons_and_string_spaces() {
    let names = rule_names("enum class E {\n  A,\n  B;\n\n  val x = 1\n}\n\nval s = \"a  b\"\n");
    assert!(!names.contains(&"no-semi"));
    assert!(!names.contains(&"no-multi-spaces"));
}

#[test]
fn flags_blank_lines_at_body_edges() {
    let names = rule_names("class A {\n\n  fun f() {\n\n    println(1)\n\n  }\n}\n");
    for rule in [
        "no-empty-first-line-in-class-body",
        "no-empty-first-line-in-method-block",
        "no-blank-line-before-rbrace",
    ] {
        assert!(names.contains(&rule), "{rule}");
    }
}
