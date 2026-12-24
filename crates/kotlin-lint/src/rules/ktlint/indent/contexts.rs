//! The indents in force: a stack with one entry for each construct the current token is in.

use super::psi::{Kind, NodeId, Tree};

/// How far the lines of a construct are indented from the line it is on.
#[derive(Clone, Copy)]
pub(super) struct Shape {
    /// When its first token starts the line.
    first: usize,
    /// When any other token does.
    middle: usize,
    /// When its last token does.
    last: usize,
}

impl Shape {
    /// Every line by `indent`.
    pub(super) fn even(indent: usize) -> Self {
        Self {
            first: indent,
            middle: indent,
            last: indent,
        }
    }

    /// Every line by `indent`, but for the closing bracket.
    pub(super) fn hanging(indent: usize) -> Self {
        Self {
            last: 0,
            ..Self::even(indent)
        }
    }

    /// Every line by `indent`, but for the brackets.
    pub(super) fn braced(indent: usize) -> Self {
        Self {
            first: 0,
            ..Self::hanging(indent)
        }
    }
}

/// The nodes a construct starts and ends at.
#[derive(Clone, Copy)]
pub(super) struct Span {
    pub(super) from: NodeId,
    pub(super) to: NodeId,
}

#[derive(Clone, Copy)]
struct Context {
    span: Span,
    /// The indent of the line the construct is on.
    outer: usize,
    shape: Shape,
    /// Whether a line break was met in it: from then on what starts in it is indented from its own lines.
    is_active: bool,
}

/// The stack.
pub(super) struct Contexts(Vec<Context>);

impl Contexts {
    /// The stack at the start of `tree`, where nothing is indented.
    pub(super) fn new(tree: &Tree<'_>) -> Self {
        Self(vec![Context {
            span: Span {
                from: 0,
                to: tree.last_leaf(0),
            },
            outer: 0,
            shape: Shape::even(0),
            is_active: true,
        }])
    }

    /// The indent a construct that starts here is measured from.
    pub(super) fn current(&self) -> usize {
        self.0.last().map_or(0, |context| {
            if context.is_active {
                context.outer + context.shape.middle
            } else {
                context.outer
            }
        })
    }

    /// Starts a construct on the current line.
    pub(super) fn open(&mut self, span: Span, shape: Shape) {
        self.open_from(span, shape, self.current());
    }

    /// Starts a construct whose own line is indented by `outer`.
    pub(super) fn open_from(&mut self, span: Span, shape: Shape, outer: usize) {
        self.0.push(Context {
            span,
            outer,
            shape,
            is_active: false,
        });
    }

    /// Goes on with the rest of a condition as the construct around the whole condition does.
    pub(super) fn reopen_condition(&mut self, span: Span, tree: &Tree<'_>) {
        let around = self
            .0
            .iter()
            .rev()
            .find(|context| tree.kind(context.span.from) != Kind::BinaryExpression)
            .copied();
        if let Some(around) = around {
            self.open_from(span, Shape::even(around.shape.middle), around.outer);
        }
    }

    /// Marks that a line ended in the innermost construct.
    pub(super) fn activate(&mut self) {
        if let Some(context) = self.0.last_mut() {
            context.is_active = true;
        }
    }

    /// Ends the constructs whose last token is `id` or inside it.
    pub(super) fn leave(&mut self, id: NodeId, tree: &Tree<'_>) {
        let inside = id..tree.past(id);
        while self
            .0
            .last()
            .is_some_and(|context| inside.contains(&context.span.to))
        {
            self.0.pop();
        }
    }

    /// The indent of the token after the line break `space`.
    pub(super) fn expected(&self, space: NodeId, tree: &Tree<'_>) -> usize {
        let Some(context) = self.0.last() else {
            return 0;
        };
        let next = tree.next_leaf(space);
        let is_at = |place: NodeId| space == place || next == Some(place);
        let indent = if is_at(tree.first_leaf(context.span.from)) {
            context.shape.first
        } else if is_at(context.span.to) {
            context.shape.last
        } else {
            context.shape.middle
        };
        context.outer + indent
    }
}
