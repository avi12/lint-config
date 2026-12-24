//! A small backtracking regular-expression matcher for the patterns detekt settings hold.
//!
//! It covers literals, escapes (`\(`, `\d`, `\w`, `\s`), `.`, character classes with ranges and
//! negation, groups, alternation, the `*`, `+`, `?` and `{n,m}` quantifiers and the `^` and `$`
//! anchors. Anything else (lookaround, back references) is unsupported: `matches_in` and
//! `matches_whole` then say they match, so the rule that asks stays quiet rather than report what
//! the real pattern allows.

use std::iter::Peekable;
use std::str::Chars;

/// One step of a pattern.
#[derive(Clone)]
enum Node {
    Char(char),
    Any,
    Class {
        is_negated: bool,
        ranges: Vec<(char, char)>,
    },
    Group(Vec<Vec<Node>>),
    Repeat {
        node: Box<Node>,
        min: usize,
        max: usize,
    },
    Start,
    End,
}

type Input<'text> = Peekable<Chars<'text>>;

fn shorthand(escaped: char) -> Node {
    let ranges = match escaped {
        'd' => vec![('0', '9')],
        'w' => vec![('a', 'z'), ('A', 'Z'), ('0', '9'), ('_', '_')],
        's' => vec![(' ', ' '), ('\t', '\t'), ('\n', '\n'), ('\r', '\r')],
        'n' => return Node::Char('\n'),
        'r' => return Node::Char('\r'),
        't' => return Node::Char('\t'),
        other => return Node::Char(other),
    };
    Node::Class {
        is_negated: false,
        ranges,
    }
}

fn parse_class(input: &mut Input<'_>) -> Option<Node> {
    let is_negated = input.next_if_eq(&'^').is_some();
    let mut ranges = Vec::new();
    loop {
        let first = input.next()?;
        if first == ']' && !ranges.is_empty() {
            return Some(Node::Class { is_negated, ranges });
        }
        let low = if first == '\\' { input.next()? } else { first };
        if input.peek() != Some(&'-') {
            ranges.push((low, low));
            continue;
        }
        input.next();
        let high = input.next()?;
        if high == ']' {
            ranges.extend([(low, low), ('-', '-')]);
            return Some(Node::Class { is_negated, ranges });
        }
        ranges.push((low, high));
    }
}

fn parse_count(input: &mut Input<'_>) -> Option<(usize, usize)> {
    let mut body = String::new();
    loop {
        match input.next()? {
            '}' => break,
            other => body.push(other),
        }
    }
    let (low, high) = body.split_once(',').unwrap_or((&body, &body));
    let min = low.trim().parse().ok()?;
    let max = if high.trim().is_empty() {
        usize::MAX
    } else {
        high.trim().parse().ok()?
    };
    Some((min, max))
}

fn parse_atom(next: char, input: &mut Input<'_>) -> Option<Node> {
    match next {
        '\\' => Some(shorthand(input.next()?)),
        '.' => Some(Node::Any),
        '^' => Some(Node::Start),
        '$' => Some(Node::End),
        '[' => parse_class(input),
        '(' => {
            input.next_if_eq(&'?').is_none().then_some(())?;
            let alternatives = parse_alternatives(input)?;
            Some(Node::Group(alternatives))
        }
        other => Some(Node::Char(other)),
    }
}

fn quantifier(symbol: char, input: &mut Input<'_>) -> Option<(usize, usize)> {
    match symbol {
        '*' => Some((0, usize::MAX)),
        '+' => Some((1, usize::MAX)),
        '?' => Some((0, 1)),
        '{' => parse_count(input),
        _ => None,
    }
}

/// Parses until the `)` that closes the group (or the end), splitting on `|`.
fn parse_alternatives(input: &mut Input<'_>) -> Option<Vec<Vec<Node>>> {
    let mut alternatives = vec![Vec::new()];
    while let Some(next) = input.next() {
        match next {
            ')' => return Some(alternatives),
            '|' => alternatives.push(Vec::new()),
            '*' | '+' | '?' | '{' => {
                let (min, max) = quantifier(next, input)?;
                input.next_if_eq(&'?');
                let last = alternatives.last_mut()?.pop()?;
                alternatives.last_mut()?.push(Node::Repeat {
                    node: Box::new(last),
                    min,
                    max,
                });
            }
            other => {
                let atom = parse_atom(other, input)?;
                alternatives.last_mut()?.push(atom);
            }
        }
    }
    Some(alternatives)
}

fn accepts(node: &Node, candidate: char) -> bool {
    match node {
        Node::Char(expected) => *expected == candidate,
        Node::Any => candidate != '\n',
        Node::Class { is_negated, ranges } => {
            let is_inside = ranges
                .iter()
                .any(|(low, high)| (*low..=*high).contains(&candidate));
            is_inside != *is_negated
        }
        _ => false,
    }
}

/// The text a match runs over and what must follow the part being matched.
struct Run<'run> {
    text: &'run [char],
}

impl Run<'_> {
    /// Matches `nodes` at `pos`, then calls `then` with where the match ended.
    fn run(&self, nodes: &[Node], pos: usize, then: &mut dyn FnMut(usize) -> bool) -> bool {
        let Some((first, rest)) = nodes.split_first() else {
            return then(pos);
        };
        match first {
            Node::Start => pos == 0 && self.run(rest, pos, then),
            Node::End => pos == self.text.len() && self.run(rest, pos, then),
            Node::Group(alternatives) => alternatives.iter().any(|alternative| {
                self.run(alternative, pos, &mut |end| self.run(rest, end, then))
            }),
            Node::Repeat { node, min, max } => self.repeat((node, *min, *max), pos, rest, then),
            single => {
                let is_match = self
                    .text
                    .get(pos)
                    .is_some_and(|candidate| accepts(single, *candidate));
                is_match && self.run(rest, pos + 1, then)
            }
        }
    }

    fn repeat(
        &self,
        (node, min, max): (&Node, usize, usize),
        pos: usize,
        rest: &[Node],
        then: &mut dyn FnMut(usize) -> bool,
    ) -> bool {
        if max > 0 {
            let more = self.run(std::slice::from_ref(node), pos, &mut |end| {
                let is_progress = end > pos;
                is_progress
                    && self.repeat(
                        (node, min.saturating_sub(1), max.saturating_sub(1)),
                        end,
                        rest,
                        then,
                    )
            });
            if more {
                return true;
            }
        }
        min == 0 && self.run(rest, pos, then)
    }
}

/// A parsed pattern; no nodes mean the syntax is beyond this matcher.
pub(in crate::rules) struct Pattern {
    nodes: Option<Vec<Node>>,
}

impl Pattern {
    /// Parses `source`.
    pub(in crate::rules) fn new(source: &str) -> Self {
        let mut input = source.chars().peekable();
        let nodes =
            parse_alternatives(&mut input).map(|alternatives| vec![Node::Group(alternatives)]);
        Self { nodes }
    }

    /// Whether the pattern matches somewhere in `text` (always, for an unsupported pattern).
    pub(in crate::rules) fn matches_in(&self, text: &str) -> bool {
        let Some(nodes) = &self.nodes else {
            return true;
        };
        let chars: Vec<char> = text.chars().collect();
        let run = Run { text: &chars };
        (0..=chars.len()).any(|start| run.run(nodes, start, &mut |_| true))
    }

    /// Whether the pattern matches all of `text` (always, for an unsupported pattern).
    pub(in crate::rules) fn matches_whole(&self, text: &str) -> bool {
        let Some(nodes) = &self.nodes else {
            return true;
        };
        let chars: Vec<char> = text.chars().collect();
        let total = chars.len();
        Run { text: &chars }.run(nodes, 0, &mut |end| end == total)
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
    fn groups_and_alternation_match_the_whole_text() {
        let pattern = Pattern::new("_|(ignore|expected).*");
        assert!(pattern.matches_whole("_"));
        assert!(pattern.matches_whole("ignoredError"));
        assert!(pattern.matches_whole("expected"));
        assert!(!pattern.matches_whole("e"));
        assert!(!pattern.matches_whole("notignored"));
    }

    #[test]
    fn counted_repeats_and_anchors() {
        assert!(Pattern::new("^a{2,3}$").matches_in("aaa"));
        assert!(!Pattern::new("^a{2,3}$").matches_in("a"));
    }

    #[test]
    fn an_unsupported_pattern_matches_everything() {
        assert!(Pattern::new("(?=a)b").matches_in("zzz"));
    }
}
