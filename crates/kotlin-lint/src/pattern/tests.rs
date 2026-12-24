//! What each part of a pattern matches.

use super::Pattern;

fn fits(pattern: &str, text: &str) -> bool {
    Pattern::parse(pattern).expect("parses").matches_whole(text)
}

#[test]
fn matches_whole_names_only() {
    assert!(fits("[a-z][a-zA-Z0-9]*", "camelCase1"));
    assert!(!fits("[a-z][a-zA-Z0-9]*", "Camel"));
    assert!(!fits("[a-z][a-zA-Z0-9]*", "snake_case"));
    assert!(fits("[A-Z][_A-Z0-9]*", "MAX_VALUE"));
}

#[test]
fn handles_groups_alternation_and_anchors() {
    assert!(fits("(_)?[a-z][A-Za-z0-9]*", "_hidden"));
    assert!(fits("[a-z]+(\\.[a-z][A-Za-z0-9]*)*", "com.foo.barBaz"));
    assert!(!fits("[a-z]+(\\.[a-z][A-Za-z0-9]*)*", "com.Foo"));
    assert!(!fits("^(is|has)[A-Z]", "isReady"));
    assert!(fits("^(is|has)[A-Z].*", "hasThing"));
    assert!(!fits("$^", "name"));
    assert!(fits("[a-z][A-Za-z0-9]*|_", "_"));
}

#[test]
fn rejects_unknown_syntax() {
    assert!(Pattern::parse("(abc").is_none());
    assert!(Pattern::parse("*a").is_none());
}

#[test]
fn finds_the_preset_owner_pattern_inside_a_text() {
    let pattern = Pattern::new(r"TODO\([A-Za-z0-9_-]+\)");
    assert!(pattern.matches_in("// TODO(avi): b"));
    assert!(!pattern.matches_in("// TODOS(avi)"));
    assert!(!pattern.matches_in("// TODO(a b)"));
}

#[test]
fn counted_repeats_and_anchors() {
    assert!(Pattern::new("^a{2,3}$").matches_in("aaa"));
    assert!(!Pattern::new("^a{2,3}$").matches_in("a"));
    assert!(fits("_|(ignore|expected).*", "ignoredError"));
    assert!(!fits("_|(ignore|expected).*", "notignored"));
}

#[test]
fn an_unsupported_pattern_matches_everything() {
    assert!(Pattern::new("(?=a)b").matches_in("zzz"));
}

#[test]
fn letters_of_any_alphabet_fit_ktlint_patterns() {
    assert!(Pattern::of_any_alphabet("[a-z][A-Za-z]*").matches_whole("\u{e9}t\u{c9}"));
    assert!(!Pattern::of_any_alphabet("[a-z][A-Za-z]*").matches_whole("\u{c9}t"));
    assert!(!fits("[a-z][A-Za-z]*", "\u{e9}t"));
}
