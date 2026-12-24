//! The walk over the tree: what each node adds to the stack of indents, and the check at each line break.

mod controls;
mod declarations;
mod expressions;

use super::closing_quotes::{self, Indents};
use super::contexts::{Contexts, Shape, Span};
use super::psi::{Kind, NodeId, Tree};
use super::table::{Construct, Form, construct};
use super::{Findings, Settings};

const KDOC_INDENT: usize = " ".len();
const CONSTRAINT_INDENT: usize = "where ".len();

struct Walk<'tree> {
    tree: &'tree Tree<'tree>,
    settings: Settings,
    contexts: Contexts,
    found: Findings,
}

/// What is wrong with the indents of `tree`. ktlint itself gives up on a file whose tree it does not expect, and so
/// does this: then there is nothing.
pub(super) fn findings(tree: &Tree<'_>, settings: Settings) -> Findings {
    let mut walk = Walk {
        tree,
        settings,
        contexts: Contexts::new(tree),
        found: Vec::new(),
    };
    let is_indented_file = tree
        .next_leaf(0)
        .is_some_and(|first| tree.kind(first) == Kind::Space && !tree.is_break(first));
    if is_indented_file {
        walk.found.push((0, "Unexpected indentation".to_owned()));
    }
    for id in 1..tree.len() {
        if walk.enter(id).is_none() {
            return Vec::new();
        }
        let mut ended = Some(id);
        while let Some(node) = ended.filter(|node| tree.past(*node) == id + 1) {
            walk.contexts.leave(node, tree);
            ended = tree.parent(node);
        }
    }
    walk.found
}

impl Walk<'_> {
    /// Opens the contexts of the node `id`; `None` when a token that has to be there is not.
    fn enter(&mut self, id: NodeId) -> Option<()> {
        let kind = self.tree.kind(id);
        if let Some(shape) = construct(kind) {
            return self.construct(id, &shape);
        }
        match kind {
            Kind::Space if self.tree.is_break(id) => self.line_break(id),
            Kind::SuperTypeList => self.super_types(id),
            Kind::SecondaryConstructor => self.secondary_constructor(id)?,
            Kind::IfExpression => self.if_expression(id)?,
            Kind::LeftBrace => self.left_brace(id)?,
            Kind::ValueParameterList if self.tree.parent_kind(id) != Kind::FunctionLiteral => {
                self.open(id, self.hanging());
            }
            Kind::LeftParen => self.condition(id)?,
            Kind::ValueParameter => self.value_parameter(id)?,
            Kind::Fun => self.function(id)?,
            Kind::Class => self.class(id)?,
            Kind::ObjectDeclaration => self.object(id)?,
            Kind::BinaryExpression => self.binary(id)?,
            Kind::DotQualified | Kind::SafeAccess => self.chain(id)?,
            Kind::Name if self.tree.parent_kind(id) == Kind::Property => {
                let property = self.tree.parent(id)?;
                self.open_to(id, self.tree.last_leaf(property), self.indented());
            }
            Kind::LiteralEntry => self.string_end(id),
            Kind::When => self.when(id)?,
            Kind::WhenEntry => self.when_entry(id)?,
            Kind::WhereWord => self.where_word(id),
            Kind::KDoc => self.doc_comment(id)?,
            Kind::For | Kind::While => self.conditional_loop(id),
            Kind::LeftBracket => self.left_bracket(id),
            _ => {}
        }
        Some(())
    }

    fn indented(&self) -> Shape {
        self.shape(Form::Indented)
    }

    fn hanging(&self) -> Shape {
        self.shape(Form::Hanging)
    }

    fn shape(&self, form: Form) -> Shape {
        match form {
            Form::Indented => Shape::even(self.settings.size),
            Form::Hanging => Shape::hanging(self.settings.size),
            Form::Flat => Shape::even(0),
        }
    }

    /// Opens a context over all of `id`.
    fn open(&mut self, id: NodeId, shape: Shape) {
        self.open_to(id, self.tree.last_leaf(id), shape);
    }

    fn open_to(&mut self, from: NodeId, to: NodeId, shape: Shape) {
        self.contexts.open(Span { from, to }, shape);
    }

    /// Opens a context from `from` to `to`; the last token of code before it, where the one around it ends.
    fn open_part(&mut self, from: NodeId, to: NodeId, shape: Shape) -> Option<NodeId> {
        self.open_to(from, to, shape);
        self.tree.previous_code_leaf(from)
    }

    fn construct(&mut self, id: NodeId, construct: &Construct) -> Option<()> {
        let mut to = self.tree.last_leaf(id);
        for (kind, form) in construct.parts {
            if let Some(part) = self.tree.child(id, *kind) {
                to = self.open_part(part, to, self.shape(*form))?;
            }
        }
        self.open_to(id, to, self.shape(construct.form));
        Some(())
    }

    /// Holds the line after the white space `space` against the innermost context.
    fn line_break(&mut self, space: NodeId) {
        self.contexts.activate();
        if self.is_free(space) {
            return;
        }
        let text = self.tree.text(space);
        let indent = text.rsplit('\n').next().unwrap_or_default();
        let offset = self.tree.start(space) + text.len() - indent.len();
        if indent.contains('\t') {
            self.found
                .push((offset, "Unexpected tab character(s)".to_owned()));
        }
        let expected = self.contexts.expected(space, self.tree);
        let is_expected = indent.len() == expected && indent.bytes().all(|byte| byte == b' ');
        if !is_expected {
            let actual = indent.chars().count();
            self.found.push((
                offset,
                format!("Unexpected indentation ({actual}) (should be {expected})"),
            ));
        }
    }

    /// Whether what follows `space` may stand anywhere: a raw string or a comment at the start of the line, and a
    /// block comment of several lines.
    fn is_free(&self, space: NodeId) -> bool {
        let Some(next) = self.tree.next_leaf(space) else {
            return false;
        };
        let kind = self.tree.kind(next);
        let text = self.tree.text(next);
        let is_raw_string = kind == Kind::OpenQuote && text.len() > 1;
        let is_block = kind == Kind::BlockComment && text.contains('\n');
        let is_at_start = self.tree.text(space).ends_with('\n');
        is_block || (is_at_start && (is_raw_string || kind.is_comment()))
    }

    fn doc_comment(&mut self, id: NodeId) -> Option<()> {
        let start = self.tree.child(id, Kind::DocStart)?;
        let first = self.tree.next_leaf(start)?;
        let end = self.tree.last_leaf(id);
        self.open_to(first, end, Shape::even(KDOC_INDENT));
        Some(())
    }

    fn string_end(&mut self, id: NodeId) {
        let is_last = self
            .tree
            .next_code_sibling(id)
            .is_some_and(|next| self.tree.kind(next) == Kind::CloseQuote);
        let template = self.tree.parent(id).filter(|_| is_last);
        if let Some(template) = template {
            let indents = Indents {
                current: self.contexts.current(),
                size: self.settings.size,
            };
            closing_quotes::check(self.tree, template, indents, &mut self.found);
        }
    }

    fn left_bracket(&mut self, id: NodeId) {
        let end = self
            .tree
            .parent(id)
            .filter(|parent| self.tree.kind(*parent) != Kind::AnnotationList)
            .and_then(|parent| self.tree.child(parent, Kind::RightBracket));
        if let Some(end) = end {
            self.open_to(id, end, Shape::braced(self.settings.size));
        }
    }
}
