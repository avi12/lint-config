//! A small backtracking regular-expression matcher for the patterns the config and the rules hold: literals, escapes
//! (`\(`, `\d`, `\w`, `\s`), `.`, character classes, groups with `|`, the quantifiers `*`, `+`, `?` and `{m,n}`, `^`
//! and `$`. A pattern beyond that (look-around, back-references) is unsupported.

/// A parsed pattern.
#[derive(Debug, Clone)]
pub(crate) struct Pattern {
    /// `None` for an unsupported pattern, which matches everything.
    root: Option<Node>,
}

#[derive(Debug, Clone)]
enum Node {
    Char(char),
    Any,
    Class {
        is_negated: bool,
        items: Vec<ClassItem>,
    },
    Group(Vec<Vec<Node>>),
    Repeat {
        inner: Box<Node>,
        min: usize,
        max: usize,
    },
    Start,
    End,
}

#[derive(Debug, Clone, Copy)]
enum ClassItem {
    Range(char, char),
    Digit,
    Lower,
    Upper,
    Word,
    Space,
}

impl ClassItem {
    fn contains(self, chr: char) -> bool {
        match self {
            Self::Range(low, high) => (low..=high).contains(&chr),
            Self::Digit => chr.is_ascii_digit(),
            Self::Lower => chr.is_lowercase(),
            Self::Upper => chr.is_uppercase(),
            Self::Word => chr.is_ascii_alphanumeric() || chr == '_',
            Self::Space => chr.is_whitespace(),
        }
    }
}

const UNBOUNDED: usize = usize::MAX;

impl Pattern {
    /// Parses `source`; `None` when it is unsupported.
    pub(crate) fn parse(source: &str) -> Option<Self> {
        let chars: Vec<char> = source.chars().collect();
        let mut parser = Parser {
            chars: &chars,
            pos: 0,
            has_wide_letters: false,
        };
        parser.whole().map(|root| Self { root: Some(root) })
    }

    /// Parses `source`; an unsupported pattern gives one that matches everything.
    pub(crate) fn new(source: &str) -> Self {
        Self::parse(source).unwrap_or(Self { root: None })
    }

    /// Parses `source` as ktlint's own naming patterns: `a-z` and `A-Z` stand for the letters of any alphabet.
    pub(crate) fn of_any_alphabet(source: &str) -> Self {
        let chars: Vec<char> = source.chars().collect();
        let mut parser = Parser {
            chars: &chars,
            pos: 0,
            has_wide_letters: true,
        };
        Self {
            root: parser.whole(),
        }
    }

    /// Whether the pattern matches all of `text`.
    pub(crate) fn matches_whole(&self, text: &str) -> bool {
        let Some(root) = &self.root else {
            return true;
        };
        let chars: Vec<char> = text.chars().collect();
        let end = chars.len();
        matches_node(root, &chars, 0, &mut |pos| pos == end)
    }

    /// Whether the pattern matches somewhere in `text`.
    pub(crate) fn matches_in(&self, text: &str) -> bool {
        let Some(root) = &self.root else {
            return true;
        };
        let chars: Vec<char> = text.chars().collect();
        (0..=chars.len()).any(|start| matches_node(root, &chars, start, &mut |_| true))
    }
}

struct Parser<'s> {
    chars: &'s [char],
    pos: usize,
    /// Whether `a-z` and `A-Z` take in every lowercase and uppercase letter there is.
    has_wide_letters: bool,
}

impl Parser<'_> {
    fn whole(&mut self) -> Option<Node> {
        let alternatives = self.alternatives()?;
        (self.pos == self.chars.len()).then_some(Node::Group(alternatives))
    }

    fn range(&self, low: char, high: char) -> ClassItem {
        match (self.has_wide_letters, low, high) {
            (true, 'a', 'z') => ClassItem::Lower,
            (true, 'A', 'Z') => ClassItem::Upper,
            _ => ClassItem::Range(low, high),
        }
    }

    /// Steps over the `?` of a lazy quantifier, which changes what is captured but not what matches.
    fn skip_lazy_mark(&mut self) {
        if self.peek() == Some('?') {
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn alternatives(&mut self) -> Option<Vec<Vec<Node>>> {
        let mut all = vec![self.sequence()?];
        while self.peek() == Some('|') {
            self.pos += 1;
            all.push(self.sequence()?);
        }
        Some(all)
    }

    fn sequence(&mut self) -> Option<Vec<Node>> {
        let mut nodes = Vec::new();
        while let Some(chr) = self.peek() {
            if chr == '|' || chr == ')' {
                break;
            }
            let atom = self.atom()?;
            nodes.push(self.repeat(atom)?);
        }
        Some(nodes)
    }

    fn atom(&mut self) -> Option<Node> {
        let chr = self.peek()?;
        self.pos += 1;
        match chr {
            '.' => Some(Node::Any),
            '^' => Some(Node::Start),
            '$' => Some(Node::End),
            '[' => self.class(),
            '(' => {
                if self.chars.get(self.pos..self.pos + 2) == Some(&['?', ':']) {
                    self.pos += 2;
                }
                let alternatives = self.alternatives()?;
                if self.peek() != Some(')') {
                    return None;
                }
                self.pos += 1;
                Some(Node::Group(alternatives))
            }
            '\\' => {
                let escaped = self.peek()?;
                self.pos += 1;
                Some(escape_node(escaped))
            }
            '*' | '+' | '?' | '{' => None,
            other => Some(Node::Char(other)),
        }
    }

    fn repeat(&mut self, atom: Node) -> Option<Node> {
        let (min, max) = match self.peek() {
            Some('*') => (0, UNBOUNDED),
            Some('+') => (1, UNBOUNDED),
            Some('?') => (0, 1),
            Some('{') => return self.counted(atom),
            _ => return Some(atom),
        };
        self.pos += 1;
        self.skip_lazy_mark();
        Some(Node::Repeat {
            inner: Box::new(atom),
            min,
            max,
        })
    }

    fn counted(&mut self, atom: Node) -> Option<Node> {
        let close = self
            .chars
            .get(self.pos..)?
            .iter()
            .position(|&chr| chr == '}')?;
        let body: String = self
            .chars
            .get(self.pos + 1..self.pos + close)?
            .iter()
            .collect();
        self.pos += close + 1;
        self.skip_lazy_mark();
        let (low, high) = match body.split_once(',') {
            Some((low, "")) => (low.parse().ok()?, UNBOUNDED),
            Some((low, high)) => (low.parse().ok()?, high.parse().ok()?),
            None => (body.parse().ok()?, body.parse().ok()?),
        };
        Some(Node::Repeat {
            inner: Box::new(atom),
            min: low,
            max: high,
        })
    }

    fn class(&mut self) -> Option<Node> {
        let is_negated = self.peek() == Some('^');
        if is_negated {
            self.pos += 1;
        }
        let mut items = Vec::new();
        loop {
            let chr = self.peek()?;
            self.pos += 1;
            if chr == ']' && !items.is_empty() {
                return Some(Node::Class { is_negated, items });
            }
            let low = if chr == '\\' {
                let escaped = self.peek()?;
                self.pos += 1;
                match escape_node(escaped) {
                    Node::Class { items: inner, .. } => {
                        items.extend(inner);
                        continue;
                    }
                    Node::Char(literal) => literal,
                    _ => return None,
                }
            } else {
                chr
            };
            let is_range = self.peek() == Some('-') && self.chars.get(self.pos + 1) != Some(&']');
            if !is_range {
                items.push(ClassItem::Range(low, low));
                continue;
            }
            let high = *self.chars.get(self.pos + 1)?;
            self.pos += 2;
            items.push(self.range(low, high));
        }
    }
}

fn escape_node(escaped: char) -> Node {
    let class = |item| Node::Class {
        is_negated: false,
        items: vec![item],
    };
    let negated = |item| Node::Class {
        is_negated: true,
        items: vec![item],
    };
    match escaped {
        'd' => class(ClassItem::Digit),
        'w' => class(ClassItem::Word),
        's' => class(ClassItem::Space),
        'D' => negated(ClassItem::Digit),
        'W' => negated(ClassItem::Word),
        'S' => negated(ClassItem::Space),
        'n' => Node::Char('\n'),
        'r' => Node::Char('\r'),
        't' => Node::Char('\t'),
        other => Node::Char(other),
    }
}

/// Matches `node` at `pos` and calls `next` with each position it can end at, until `next` accepts one.
fn matches_node(
    node: &Node,
    text: &[char],
    pos: usize,
    next: &mut dyn FnMut(usize) -> bool,
) -> bool {
    match node {
        Node::Char(expected) => text.get(pos) == Some(expected) && next(pos + 1),
        Node::Any => text.get(pos).is_some_and(|&chr| chr != '\n') && next(pos + 1),
        Node::Class { is_negated, items } => text.get(pos).is_some_and(|&chr| {
            items.iter().any(|item| item.contains(chr)) != *is_negated && next(pos + 1)
        }),
        Node::Start => pos == 0 && next(pos),
        Node::End => pos == text.len() && next(pos),
        Node::Group(alternatives) => alternatives
            .iter()
            .any(|sequence| matches_sequence(sequence, text, pos, next)),
        Node::Repeat { inner, min, max } => matches_repeat(inner, (*min, *max), text, pos, next),
    }
}

fn matches_sequence(
    sequence: &[Node],
    text: &[char],
    pos: usize,
    next: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let Some((first, rest)) = sequence.split_first() else {
        return next(pos);
    };
    matches_node(first, text, pos, &mut |after| {
        matches_sequence(rest, text, after, next)
    })
}

fn matches_repeat(
    inner: &Node,
    bounds: (usize, usize),
    text: &[char],
    pos: usize,
    next: &mut dyn FnMut(usize) -> bool,
) -> bool {
    let (min, max) = bounds;
    if max > 0 {
        let more = (
            min.saturating_sub(1),
            max.saturating_sub(usize::from(max != UNBOUNDED)),
        );
        let is_taken = matches_node(inner, text, pos, &mut |after| {
            after > pos && matches_repeat(inner, more, text, after, next)
        });
        if is_taken {
            return true;
        }
    }
    min == 0 && next(pos)
}

#[cfg(test)]
mod tests;
