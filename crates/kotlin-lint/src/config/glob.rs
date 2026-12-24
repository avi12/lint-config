//! Path globs as detekt's `excludes` write them: `*` stays in a folder, `**` crosses folders, `?` is one character.

/// Whether `pattern` matches the whole of `path`; `\` in `path` counts as `/`.
#[must_use]
pub(super) fn matches(pattern: &str, path: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let path: Vec<char> = path
        .chars()
        .map(|glyph| if glyph == '\\' { '/' } else { glyph })
        .collect();
    walk(&pattern, &path)
}

fn walk(pattern: &[char], text: &[char]) -> bool {
    let Some((&head, rest)) = pattern.split_first() else {
        return text.is_empty();
    };
    match head {
        '*' => {
            let (is_deep, rest) = match rest.split_first() {
                Some(('*', after)) => (true, after),
                _ => (false, rest),
            };
            // `**/` also matches no folder at all.
            let is_slash_next = is_deep && rest.first() == Some(&'/');
            if is_slash_next && rest.get(1..).is_some_and(|after| walk(after, text)) {
                return true;
            }
            (0..=text.len()).any(|taken| {
                let crossed = text.get(..taken).unwrap_or_default();
                let is_blocked = !is_deep && crossed.contains(&'/');
                !is_blocked && text.get(taken..).is_some_and(|tail| walk(rest, tail))
            })
        }
        '?' => text
            .split_first()
            .is_some_and(|(&glyph, tail)| glyph != '/' && walk(rest, tail)),
        literal => text
            .split_first()
            .is_some_and(|(&glyph, tail)| glyph == literal && walk(rest, tail)),
    }
}

#[cfg(test)]
mod tests {
    use super::matches;

    #[test]
    fn star_stays_in_a_folder_and_double_star_crosses() {
        assert!(matches("**/a/B.kt", "C:/x/y/a/B.kt"));
        assert!(matches("**/a/B.kt", "a/B.kt"));
        assert!(matches("**/*.kt", "x/y/z.kt"));
        assert!(!matches("a/*.kt", "a/b/c.kt"));
        assert!(matches("**/split/**/W.kt", "r\\split\\s\\t\\W.kt"));
    }
}
