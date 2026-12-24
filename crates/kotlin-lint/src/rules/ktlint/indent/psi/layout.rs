//! Lays what the parser made out as a tree, white space and comments put where the compiler puts them.

use super::kind::Kind;
use super::lexer::Token;
use super::parser::{Binding, Element, Item};
use super::tree::{Node, NodeId, Tree};

/// The bytes `/**` and `*/` take.
const DOC_START: usize = "/**".len();
const DOC_END: usize = "*/".len();

/// Lays `file` out over all of `tokens`.
pub(super) fn build<'src>(text: &'src str, tokens: &[Token], file: &Element) -> Tree<'src> {
    let mut builder = Builder {
        tree: Tree {
            text,
            nodes: Vec::with_capacity(tokens.len() * 2),
        },
        tokens,
        next: 0,
    };
    let root = builder.open(Kind::File, Parent::default());
    let mut place = Parent {
        id: Some(root),
        last: None,
    };
    builder.parts(&file.parts, &mut place);
    builder.trivia(tokens.len(), &mut place);
    builder.finish(root);
    builder.tree
}

/// Where the next node goes: inside `id`, after `last`.
#[derive(Clone, Copy, Default)]
struct Parent {
    id: Option<NodeId>,
    last: Option<NodeId>,
}

struct Builder<'src, 'tok> {
    tree: Tree<'src>,
    tokens: &'tok [Token],
    /// The first token not in the tree yet.
    next: usize,
}

impl Builder<'_, '_> {
    fn add(&mut self, kind: Kind, start: usize, end: usize, place: Parent) -> NodeId {
        let id = self.tree.nodes.len();
        self.tree.nodes.push(Node {
            kind,
            start,
            end,
            parent: place.id,
            before: place.last,
            past: id + 1,
        });
        id
    }

    fn open(&mut self, kind: Kind, place: Parent) -> NodeId {
        let start = self
            .tokens
            .get(self.next)
            .map_or(self.tree.text.len(), |token| token.start);
        self.add(kind, start, start, place)
    }

    /// Ends the element `id` after the last node added.
    fn finish(&mut self, id: NodeId) {
        let past = self.tree.nodes.len();
        let end = self.tree.nodes.last().map_or(0, |node| node.end);
        if let Some(node) = self.tree.nodes.get_mut(id) {
            node.past = past;
            node.end = end.max(node.start);
        }
    }

    fn parts(&mut self, parts: &[Item], place: &mut Parent) {
        for part in parts {
            match part {
                Item::Token { kind, raw, count } => {
                    self.trivia(*raw, place);
                    let last = raw + count - 1;
                    if let (Some(first), Some(last)) =
                        (self.tokens.get(*raw), self.tokens.get(last))
                    {
                        place.last = Some(self.add(*kind, first.start, last.end, *place));
                    }
                    self.next = raw + count;
                }
                Item::Element(element) => self.element(element, place),
            }
        }
    }

    fn element(&mut self, element: &Element, place: &mut Parent) {
        let gap = self.gap();
        let own = self.leading(gap, element.binding);
        self.trivia(own, place);
        let id = self.open(element.kind, *place);
        let mut inside = Parent {
            id: Some(id),
            last: None,
        };
        self.parts(&element.parts, &mut inside);
        let gap = self.gap();
        let own = self.trailing(gap, element.binding);
        self.trivia(own, &mut inside);
        self.finish(id);
        place.last = Some(id);
    }

    /// The end of the white space and comments from the next token on.
    fn gap(&self) -> usize {
        let count = self
            .tokens
            .get(self.next..)
            .unwrap_or_default()
            .iter()
            .take_while(|token| token.kind.is_trivia())
            .count();
        self.next + count
    }

    fn trivia_at(&self, index: usize) -> Option<Kind> {
        self.tokens.get(index).map(|token| token.kind)
    }

    /// The line breaks in the white space at `index`.
    fn breaks_at(&self, index: usize) -> usize {
        self.tokens
            .get(index)
            .filter(|token| token.kind == Kind::Space)
            .and_then(|token| self.tree.text.get(token.start..token.end))
            .map_or(0, |space| space.matches('\n').count())
    }

    /// Which of the tokens up to `gap` is the first that belongs to the element after them.
    fn leading(&self, gap: usize, binding: Binding) -> usize {
        if binding == Binding::Bare {
            return gap;
        }
        if binding == Binding::Tied {
            return self.next;
        }
        if binding == Binding::Filled {
            let is_spaced = self.next < gap && self.trivia_at(self.next) == Some(Kind::Space);
            return self.next + usize::from(is_spaced);
        }
        let doc = (self.next..gap)
            .rev()
            .find(|index| self.trivia_at(*index) == Some(Kind::DocComment));
        if let Some(doc) = doc {
            return doc;
        }
        let mut first = gap;
        if binding == Binding::Commented {
            for index in (self.next..gap).rev() {
                if self.trivia_at(index) == Some(Kind::Space) {
                    if self.breaks_at(index) > 1 {
                        break;
                    }
                } else if index == self.next || self.breaks_at(index - 1) > 0 {
                    first = index;
                }
            }
        }
        first
    }

    /// Which of the tokens up to `gap` is the first that does not belong to the element before them.
    fn trailing(&self, gap: usize, binding: Binding) -> usize {
        match binding {
            Binding::Bare | Binding::Tied => self.next,
            Binding::Filled => {
                let is_spaced = self.next < gap && self.trivia_at(gap - 1) == Some(Kind::Space);
                gap - usize::from(is_spaced)
            }
            Binding::Documented | Binding::Commented => {
                let mut past = self.next;
                for index in self.next..gap {
                    match self.trivia_at(index) {
                        Some(Kind::Space) if self.breaks_at(index) == 0 => {}
                        Some(Kind::LineComment | Kind::BlockComment) => past = index + 1,
                        _ => break,
                    }
                }
                past
            }
        }
    }

    /// Adds the white space and comments before the token `until`.
    fn trivia(&mut self, until: usize, place: &mut Parent) {
        while self.next < until {
            let Some(token) = self.tokens.get(self.next).copied() else {
                return;
            };
            self.next += 1;
            let id = if token.kind == Kind::DocComment {
                self.doc_comment(token, *place)
            } else {
                self.add(token.kind, token.start, token.end, *place)
            };
            place.last = Some(id);
        }
    }

    /// Adds a `KDoc`, whose line breaks are white space of their own.
    fn doc_comment(&mut self, token: Token, place: Parent) -> NodeId {
        let id = self.add(Kind::KDoc, token.start, token.end, place);
        let text = self.tree.text;
        let body_start = token.start + DOC_START;
        let body_end = token.end.saturating_sub(DOC_END).max(body_start);
        let mut inside = Parent {
            id: Some(id),
            last: None,
        };
        let mut position = body_start;
        inside.last = Some(self.add(Kind::DocStart, token.start, body_start, inside));
        while let Some(rest) = text.get(position..body_end).filter(|rest| !rest.is_empty()) {
            let line = rest.find('\n').unwrap_or(rest.len());
            let words = rest.get(..line).unwrap_or_default().trim_end().len();
            let words = if line == rest.len() { line } else { words };
            if words > 0 {
                let end = position + words;
                inside.last = Some(self.add(Kind::DocText, position, end, inside));
                position = end;
                continue;
            }
            let end = position + (rest.len() - rest.trim_start().len());
            inside.last = Some(self.add(Kind::Space, position, end, inside));
            position = end;
        }
        self.add(Kind::DocEnd, body_end, token.end, inside);
        self.finish(id);
        id
    }
}
