//! Each rule against a small file: what it flags and what ktlint also lets pass.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use support::{config_with_detekt, lint_ktlint};

fn rule_names(text: &str) -> Vec<&'static str> {
    lint_ktlint(text).iter().map(|found| found.rule).collect()
}

fn long(prefix: &str) -> String {
    format!("{prefix}{}", "word ".repeat(30))
}

#[test]
fn a_clean_file_has_no_findings() {
    assert_eq!(lint_ktlint("package a\n\nclass A\n"), []);
}

#[test]
fn flags_a_wildcard_import() {
    assert_eq!(
        rule_names("package a\n\nimport x.y.*\n\nclass A\n"),
        ["no-wildcard-imports"]
    );
    assert_eq!(
        lint_ktlint("package a\n\nimport x.y.Z\n\nclass A : Z\n"),
        []
    );
}

#[test]
fn flags_trailing_spaces_and_a_missing_final_newline() {
    assert_eq!(
        rule_names("package a\n\nclass A \n"),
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
    let findings = lint_ktlint(&format!(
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
    let raw = format!("val a =\n  \"\"\"\n  {}\n  \"\"\"\n", "word ".repeat(30));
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
    assert!(
        rule_names(&text)
            .iter()
            .all(|rule| *rule != "max-line-length")
    );
}

#[test]
fn a_detekt_rule_the_config_excludes_or_disables_does_not_run() {
    let config = config_with_detekt("s:\n  R:\n    active: false\n    excludes: [\"**/A.kt\"]\n");
    assert!(!config.detekt.is_enabled("R", "x/A.kt", true));
    assert!(config.detekt.is_enabled("Other", "x/A.kt", true));
}
