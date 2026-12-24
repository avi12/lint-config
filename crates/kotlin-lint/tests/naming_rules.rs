//! The naming rules on small Kotlin snippets, with what the real ktlint and detekt report.

#[expect(dead_code, reason = "each test file uses a part of the shared helpers")]
mod support;

use kotlin_lint::config::Config;
use support::{config_with_detekt, lint_at, lint_with, rule_names};

fn has(names: &[&str], rule: &str) -> bool {
    names.contains(&rule)
}

fn count(text: &str, rule: &str) -> usize {
    rule_names(text)
        .iter()
        .filter(|name| **name == rule)
        .count()
}

#[test]
fn flags_class_names_in_both_tools() {
    let names = rule_names("class bad_name\n");
    assert!(has(&names, "class-naming"));
    assert!(has(&names, "ClassNaming"));
    assert!(!has(&rule_names("class GoodName\n"), "ClassNaming"));
}

#[test]
fn flags_enum_entries_by_the_configured_pattern() {
    let text = "enum class E {\n  Camel,\n  UP_PER\n}\n";
    assert_eq!(count(text, "EnumNaming"), 0);
    let strict =
        config_with_detekt("naming:\n  EnumNaming:\n    enumEntryPattern: '[A-Z][A-Z0-9_]*'\n");
    let found = lint_with(text, &strict);
    let hits: Vec<_> = found
        .iter()
        .filter(|finding| finding.rule == "EnumNaming")
        .collect();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits.first().map(|finding| finding.line), Some(2));
}

#[test]
fn flags_the_single_declaration_that_does_not_match_the_file() {
    let names = rule_names("class Other\n");
    assert!(has(&names, "MatchingDeclarationName"));
    assert!(has(&names, "filename"));
    assert!(!has(&rule_names("class A\n"), "MatchingDeclarationName"));
    assert!(!has(
        &rule_names("class A\nclass Other\n"),
        "MatchingDeclarationName"
    ));
    assert!(!has(
        &rule_names("private class Other\n"),
        "MatchingDeclarationName"
    ));
}

#[test]
fn matching_declaration_name_wants_the_class_first_by_default() {
    let text = "fun helper() = 1\n\nclass Other\n";
    assert!(!has(&rule_names(text), "MatchingDeclarationName"));
    let loose = config_with_detekt("naming:\n  MatchingDeclarationName:\n    mustBeFirst: false\n");
    let found = lint_with(text, &loose);
    assert!(
        found
            .iter()
            .any(|finding| finding.rule == "MatchingDeclarationName")
    );
}

#[test]
fn filename_asks_for_pascal_case_when_no_class_decides() {
    let config = Config::default();
    let text = "fun a() = 1\n";
    let found = lint_at("src/utils.kt", text, &config);
    let message = found
        .iter()
        .find(|finding| finding.rule == "filename")
        .map(|finding| finding.message.clone());
    assert_eq!(
        message.as_deref(),
        Some("File name 'utils.kt' should conform PascalCase")
    );
    assert!(
        lint_at("src/Utils.kt", text, &config)
            .iter()
            .all(|finding| finding.rule != "filename")
    );
}

#[test]
fn filename_counts_extension_functions_as_part_of_the_class() {
    let config = Config::default();
    let related = "class Thing\n\nfun Thing.extra() = 1\n";
    let unrelated = "class Thing\n\nfun helper() = 1\n";
    assert!(
        lint_at("Other.kt", related, &config)
            .iter()
            .any(|finding| finding.rule == "filename")
    );
    assert!(
        lint_at("Other.kt", unrelated, &config)
            .iter()
            .all(|finding| finding.rule != "filename")
    );
}

#[test]
fn function_naming_lets_factories_and_overrides_through() {
    let text =
        "class A {\n  fun Make(): Make = Make()\n  override fun Over() {}\n  fun Bad() {}\n}\n";
    let found = lint_with(text, &Config::default());
    let lines: Vec<usize> = found
        .iter()
        .filter(|finding| finding.rule == "function-naming" || finding.rule == "FunctionNaming")
        .map(|finding| finding.line)
        .collect();
    assert_eq!(lines, vec![4, 4]);
}

#[test]
fn backticked_function_names_need_a_test_library_import() {
    let plain = "class A {\n  fun `does it`() {}\n}\n";
    assert!(has(&rule_names(plain), "function-naming"));
    let test = "import org.junit.Test\n\nclass A {\n  fun `does it`() {}\n}\n";
    assert!(!has(&rule_names(test), "function-naming"));
}

#[test]
fn function_naming_skips_test_folders_unless_the_config_says_otherwise() {
    let text = "class A {\n  fun `does it`() {}\n}\n";
    let config = Config::default();
    assert!(
        lint_at("host/src/test/A.kt", text, &config)
            .iter()
            .all(|finding| finding.rule != "FunctionNaming")
    );
    assert!(
        lint_at("host/src/main/A.kt", text, &config)
            .iter()
            .any(|finding| finding.rule == "FunctionNaming")
    );
}

#[test]
fn flags_parameter_names() {
    let text = "class A(val Bad: Int, ok: Int) {\n  fun f(Par: Int) {}\n}\n";
    let names = rule_names(text);
    assert!(has(&names, "ConstructorParameterNaming"));
    assert!(has(&names, "FunctionParameterNaming"));
    let override_text = "class A : B() {\n  override fun f(Par: Int) {}\n}\n";
    assert!(!has(&rule_names(override_text), "FunctionParameterNaming"));
}

#[test]
fn length_rules_follow_the_config() {
    let text = "class A {\n  fun a() = 1\n  fun veryLongFunctionName() = 1\n}\n";
    assert!(!has(&rule_names(text), "FunctionMinLength"));
    let config = config_with_detekt(
        "naming:\n  FunctionMinLength:\n    active: true\n    minimumFunctionNameLength: 2\n  FunctionMaxLength:\n    active: true\n    maximumFunctionNameLength: 10\n",
    );
    let found = lint_with(text, &config);
    let rules: Vec<_> = found.iter().map(|finding| finding.rule).collect();
    assert!(rules.contains(&"FunctionMinLength"));
    assert!(rules.contains(&"FunctionMaxLength"));
}

#[test]
fn variable_length_rules_check_properties_not_parameters() {
    let text = "class A(val x: Int) {\n  fun f(y: Int) {\n    val z = 1\n  }\n}\n";
    let config = config_with_detekt(
        "naming:\n  VariableMinLength:\n    active: true\n    minimumVariableNameLength: 2\n",
    );
    let found = lint_with(text, &config);
    let lines: Vec<usize> = found
        .iter()
        .filter(|finding| finding.rule == "VariableMinLength")
        .map(|finding| finding.line)
        .collect();
    assert_eq!(lines, vec![3]);
}

#[test]
fn property_naming_follows_ktlint_for_each_owner() {
    let text = "const val bad = 1\nval topAnything_Goes = 1\nvar Bad = 1\nobject O {\n  val Free_Name = 1\n}\nclass C {\n  val Member = 1\n}\n";
    let found = lint_with(text, &Config::default());
    let lines: Vec<usize> = found
        .iter()
        .filter(|finding| finding.rule == "property-naming")
        .map(|finding| finding.line)
        .collect();
    assert_eq!(lines, vec![1, 3, 8]);
}

#[test]
fn detekt_property_rules_split_by_owner() {
    let text = "const val Bad_Const = 1\nval Fine_top = 1\nobject O {\n  const val low = 1\n}\nclass C {\n  val Member = 1\n  companion object {\n    val Fine = 1\n  }\n}\n";
    let config = config_with_detekt(
        "naming:\n  ObjectPropertyNaming:\n    constantPattern: '[A-Z][_A-Z0-9]*'\n",
    );
    let found = lint_with(text, &config);
    let pick = |rule: &str| -> Vec<usize> {
        found
            .iter()
            .filter(|finding| finding.rule == rule)
            .map(|finding| finding.line)
            .collect()
    };
    assert_eq!(pick("TopLevelPropertyNaming"), vec![1]);
    assert_eq!(pick("ObjectPropertyNaming"), vec![4]);
    assert_eq!(pick("VariableNaming"), vec![7]);
}

#[test]
fn package_rules_differ_on_what_they_flag() {
    let upper = rule_names("package com.Foo\n");
    assert!(has(&upper, "package-name"));
    assert!(has(&upper, "PackageNaming"));
    let underscore = lint_with("package com.foo_bar\n", &Config::default());
    let message = underscore
        .iter()
        .find(|finding| finding.rule == "package-name")
        .map(|finding| finding.message.clone());
    assert_eq!(
        message.as_deref(),
        Some("Package name must not contain underscore")
    );
    assert!(!has(&rule_names("package com.foo.bar2\n"), "PackageNaming"));
}

#[test]
fn forbidden_class_names_are_off_until_configured() {
    let text = "class FooBadBar\n";
    assert!(!has(&rule_names(text), "ForbiddenClassName"));
    let config = config_with_detekt(
        "naming:\n  ForbiddenClassName:\n    active: true\n    forbiddenName: ['bad', 'foo']\n",
    );
    let found = lint_with(text, &config);
    let message = found
        .iter()
        .find(|finding| finding.rule == "ForbiddenClassName")
        .map(|finding| finding.message.clone());
    assert_eq!(
        message.as_deref(),
        Some("Class name FooBadBar is forbidden as it contains: bad, foo")
    );
}
