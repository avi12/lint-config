//! A small regular-expression matcher for the patterns detekt settings hold (`allowedPatterns`).
//!
//! It covers literals, escapes (`\(`, `\d`, `\w`, `\s`), `.`, character classes with ranges and
//! negation, and the `*`, `+` and `?` quantifiers, which is what those settings use. A pattern with
//! anything else (groups, alternation, counted repeats) is unsupported and `matches_in` says it
//! matches, so the rule that asks stays quiet rather than report what the real pattern allows.

/// One thing a pattern matches at a position.
#[derive(Clone)]
enum Atom {
    Char(char),
    Any,
    Class {
        is_negated: bool,
        ranges: Vec<(char, char)>,
    },
}

impl Atom {
    fn accepts(&self, candidate: char) -> bool {
        match self {
            Self::Char(expected) => *expected == candidate,
            Self::Any => candidate != '\n',
            Self::Class { is_negated, ranges } => {
                let is_inside = ranges
                    .iter()
                    .any(|(low, high)| (*low..=*high).contains(&candidate));
                is_inside != *is_negated
            }
        }
    }
}

/// An atom with how many times it may repeat.
#[derive(Clone)]
struct Piece {
    atom: Atom,
    min: usize,
    max: usize,
}

/// A parsed pattern; `None` pieces mean the syntax is beyond this matcher.
pub(super) struct Pattern {
    pieces: Option<Vec<Piece>>,
}

fn escape_class(escaped: char) -> Atom {
    let ranges = match escaped {
        'd' => vec![('0', '9')],
        'w' => vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')],
        's' => vec![(' ', ' '), ('\t', '\t'), ('\n', '\n'), ('\r', '\r')],
        other => return Atom::Char(other),
    };
    Atom::Class {
        is_negated: false,
        ranges,
    }
}

fn parse_class(chars: &mut std::iter::Peekable<std::str::Chars<'_>>) -> Option<Atom> {
    let is_negated = chars.next_if_eq(&'^').is_some();
    let mut ranges = Vec::new();
    loop {
        let first = chars.next()?;
        if first == ']' && !ranges.is_empty() {
            return Some(Atom::Class { is_negated, ranges });
        }
        let low = if first == '\\' { chars.next()? } else { first };
        let is_range = chars.peek() == Some(&'-');
        if !is_range {
            ranges.push((low, low));
            continue;
        }
        chars.next();
        let high = chars.next()?;
        if high == ']' {
            ranges.push((low, low));
            ranges.push(('-', '-'));
            return Some(Atom::Class { is_negated, ranges });
        }
        ranges.push((low, high));
    }
}

fn parse(source: &str) -> Option<Vec<Piece>> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(next) = chars.next() {
        let atom = match next {
            '\\' => escape_class(chars.next()?),
            '.' => Atom::Any,
            '[' => parse_class(&mut chars)?,
            '(' | ')' | '|' | '{' | '^' | '$' => return None,
            '*' | '+' | '?' => {
                let last = pieces.last_mut()?;
                (last.min, last.max) = match next {
                    '*' => (0, usize::MAX),
                    '+' => (1, usize::MAX),
                    _ => (0, 1),
                };
                continue;
            }
            other => Atom::Char(other),
        };
        pieces.push(Piece {
            atom,
            min: 1,
            max: 1,
        });
    }
    Some(pieces)
}

fn matches_from(pieces: &[Piece], text: &[char]) -> bool {
    let Some((piece, rest)) = pieces.split_first() else {
        return true;
    };
    let available = text
        .iter()
        .take(piece.max)
        .take_while(|candidate| piece.atom.accepts(**candidate))
        .count();
    (piece.min..=available)
        .rev()
        .any(|count| matches_from(rest, text.get(count..).unwrap_or_default()))
}

impl Pattern {
    /// Parses `source`.
    pub(super) fn new(source: &str) -> Self {
        Self {
            pieces: parse(source),
        }
    }

    /// Whether the pattern matches somewhere in `text` (always, for an unsupported pattern).
    pub(super) fn matches_in(&self, text: &str) -> bool {
        let Some(pieces) = &self.pieces else {
            return true;
        };
        let chars: Vec<char> = text.chars().collect();
        (0..=chars.len()).any(|start| matches_from(pieces, chars.get(start..).unwrap_or_default()))
    }
}

#[cfg(test)]
mod tests {
    use super::Pattern;

    #[test]
    fn matches_the_preset_owner_pattern() {
        let pattern = Pattern::new(r"TODO\([A-Za-z0-9_-]+\)");
        assert!(pattern.matches_in("// TODO(avi): b"));
        assert!(!pattern.matches_in("// TODOS(avi)"));
        assert!(!pattern.matches_in("// TODO(a b)"));
    }

    #[test]
    fn an_unsupported_pattern_matches_everything() {
        assert!(Pattern::new("a|b").matches_in("zzz"));
    }
}
