//! A small regular-expression matcher for the naming patterns the config holds (`[a-z][A-Za-z0-9]*`,
//! `^(is|has)[A-Z]`, `[a-z]+(\.[a-z][A-Za-z0-9]*)*`): classes, groups, alternation, repeats and anchors.

/// A parsed pattern that tells whether a whole name fits it.
#[derive(Debug, Clone)]
pub(super) struct Pattern {
    root: Node,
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
    Word,
    Space,
}

impl ClassItem {
    fn contains(self, chr: char) -> bool {
        match self {
            Self::Range(low, high) => (low..=high).contains(&chr),
            Self::Digit => chr.is_ascii_digit(),
            Self::Word => chr.is_ascii_alphanumeric() || chr == '_',
            Self::Space => chr.is_whitespace(),
        }
    }
}

const UNBOUNDED: usize = usize::MAX;

impl Pattern {
    /// Parses `source`; `None` when it uses syntax this matcher does not know.
    pub(super) fn parse(source: &str) -> Option<Self> {
        let chars: Vec<char> = source.chars().collect();
        let mut parser = Parser {
            chars: &chars,
            pos: 0,
        };
        let alternatives = parser.alternatives()?;
        if parser.pos != chars.len() {
            return None;
        }
        Some(Self {
            root: Node::Group(alternatives),
        })
    }

    /// Whether the whole of `text` matches (Kotlin's `Regex.matches`).
    pub(super) fn is_full_match(&self, text: &str) -> bool {
        let chars: Vec<char> = text.chars().collect();
        let end = chars.len();
        matches_node(&self.root, &chars, 0, &mut |pos| pos == end)
    }
}

struct Parser<'s> {
    chars: &'s [char],
    pos: usize,
}

impl Parser<'_> {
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
            items.push(ClassItem::Range(low, high));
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
        't' => Node::Char('\t'),
        other => Node::Char(other),
    }
}

/// Matches `node` pos `pos` and calls `next` with each position it can end pos, until `next` accepts one.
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
mod tests {
    use super::Pattern;

    fn fits(pattern: &str, text: &str) -> bool {
        Pattern::parse(pattern).expect("parses").is_full_match(text)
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
}
