//! Each rule against a small file: what it flags and what ktlint also lets pass.

use kotlin_lint::finding::Finding;
use kotlin_lint::rules;
use kotlin_lint::source::SourceFile;

fn lint_text(text: &str) -> Vec<Finding> {
    let file = SourceFile::parse("A.kt".to_owned(), text.to_owned()).expect("parses");
    let mut found = Vec::new();
    for rule in rules::all() {
        rule.check(&file, &mut rules::Report::new(&file, rule, &mut found));
    }
    found
}

fn rule_names(text: &str) -> Vec<&'static str> {
    lint_text(text).iter().map(|finding| finding.rule).collect()
}

fn long(prefix: &str) -> String {
    format!("{prefix}{}", "word ".repeat(30))
}

#[test]
fn a_clean_file_has_no_findings() {
    assert_eq!(lint_text("package a\n\nclass A\n"), []);
}

#[test]
fn flags_a_wildcard_import() {
    assert_eq!(
        rule_names("package a\n\nimport x.y.*\n"),
        ["no-wildcard-imports"]
    );
    assert_eq!(lint_text("package a\n\nimport x.y.Z\n"), []);
}

#[test]
fn flags_trailing_spaces_and_a_missing_final_newline() {
    assert_eq!(
        rule_names("package a \n\nclass A\n"),
        ["no-trailing-spaces"]
    );
    assert_eq!(rule_names("package a\n\nclass A"), ["final-newline"]);
}

#[test]
fn flags_consecutive_blank_lines_once_per_extra_line() {
    assert_eq!(
        rule_names("package a\n\n\nclass A\n"),
        ["no-consecutive-blank-lines"]
    );
}

#[test]
fn a_long_code_line_is_flagged_at_the_limit_with_the_ktlint_words() {
    let findings = lint_text(&format!(
        "package a\n\nval a = \"{}\"\n",
        "word ".repeat(30)
    ));
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].column, 120);
    assert_eq!(
        findings[0].to_string(),
        "A.kt:3:120: Exceeded max line length (120) (standard:max-line-length)"
    );
}

#[test]
fn ktlint_lets_these_long_lines_pass() {
    let comment = long("// ");
    let kdoc = format!("{}*/", long("/** "));
    let lone_string = format!(
        "val a = listOf(\n  \"{}\",\n  \"x\"\n)\n",
        "word ".repeat(30)
    );
    let raw = format!("val a = \"\"\"{}\"\"\"\n", "word ".repeat(30));
    for text in [comment, kdoc, lone_string, raw] {
        let full = format!("package a\n\n{text}\n");
        assert!(
            rule_names(&full)
                .iter()
                .all(|rule| *rule != "max-line-length"),
            "{full}"
        );
    }
}

#[test]
fn a_long_import_line_passes() {
    let text = format!("package a\n\nimport {}\n", "x.".repeat(70));
    assert_eq!(lint_text(&text), []);
}
