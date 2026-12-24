//! The token list with bracket pairs and roles, and the questions rules ask of it.

use super::lexer::tokenize;
use super::modifiers::{self, ModifierList};
use super::roles::Role;
use super::token::{Kind, Token};
use super::{angles, declarations};

/// Words that end an operand though they are keywords.
const OPERAND_KEYWORDS: [&str; 5] = ["false", "null", "super", "this", "true"];
/// Symbols that end an operand.
const OPERAND_SYMBOLS: [&str; 5] = [")", "]", "}", "!!", ">"];

/// The parameters between two tokens, brackets excluded.
#[derive(Clone, Copy, Debug)]
pub(in crate::rules::ktlint::inline) struct ParameterList {
    /// The token before the list: its `(`, or the last one before a lambda's first parameter.
    pub(in crate::rules::ktlint::inline) open: usize,
    /// The token after the list: its `)`, or the first one after a lambda's last parameter.
    pub(in crate::rules::ktlint::inline) close: usize,
}

/// The tokens a `fun` declaration is recognised by; 0 stands for one it does not have.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::rules::ktlint::inline) struct Function {
    /// The first token of the receiver's type.
    pub(in crate::rules::ktlint::inline) receiver: usize,
    /// The name.
    pub(in crate::rules::ktlint::inline) name: usize,
    /// The `(` of the parameters.
    pub(in crate::rules::ktlint::inline) parameters: usize,
    /// The `:` of the return type.
    pub(in crate::rules::ktlint::inline) colon: usize,
    /// The `=` of an expression body.
    pub(in crate::rules::ktlint::inline) assignment: usize,
    /// The `{` of a block body.
    pub(in crate::rules::ktlint::inline) block: usize,
}

/// A file as its tokens and the part each one plays.
#[derive(Debug)]
pub(in crate::rules::ktlint::inline) struct Outline {
    pub(super) text: String,
    pub(super) tokens: Vec<Token>,
    /// The other bracket of a pair, 0 for a token that has none.
    pub(super) partners: Vec<usize>,
    pub(super) roles: Vec<Role>,
    /// Every function, in order.
    pub(in crate::rules::ktlint::inline) functions: Vec<Function>,
    /// Every parameter list.
    pub(in crate::rules::ktlint::inline) parameter_lists: Vec<ParameterList>,
    /// Every modifier list.
    pub(in crate::rules::ktlint::inline) modifier_lists: Vec<ModifierList>,
}

impl Outline {
    /// Reads `text`.
    pub(super) fn new(text: &str) -> Self {
        let tokens = tokenize(text);
        let count = tokens.len();
        let mut outline = Self {
            text: text.to_owned(),
            tokens,
            partners: vec![0; count],
            roles: vec![Role::Plain; count],
            functions: Vec::new(),
            parameter_lists: Vec::new(),
            modifier_lists: Vec::new(),
        };
        outline.pair_brackets();
        angles::mark(&mut outline);
        declarations::mark(&mut outline);
        modifiers::collect(&mut outline);
        outline
    }

    fn pair_brackets(&mut self) {
        let mut open: Vec<usize> = Vec::new();
        for i in 0..self.tokens.len() {
            let is_opening = matches!(self.symbol(i), "(" | "[" | "{")
                || matches!(self.kind(i), Kind::OpenQuote | Kind::TemplateStart);
            if is_opening {
                open.push(i);
                continue;
            }
            let wanted = match (self.kind(i), self.text(i)) {
                (Kind::Symbol, ")") => "(",
                (Kind::Symbol, "]") => "[",
                (Kind::Symbol, "}") => "{",
                (Kind::TemplateEnd, _) => "${",
                (Kind::CloseQuote, quote) => quote,
                _ => continue,
            };
            let is_matched = open.last().is_some_and(|last| self.text(*last) == wanted);
            if is_matched && let Some(start) = open.pop() {
                self.set_partners(start, i);
            }
        }
    }

    pub(super) fn set_partners(&mut self, open: usize, close: usize) {
        for (from, to) in [(open, close), (close, open)] {
            if let Some(partner) = self.partners.get_mut(from) {
                *partner = to;
            }
        }
    }

    pub(super) fn set_role(&mut self, i: usize, role: Role) {
        if let Some(slot) = self.roles.get_mut(i) {
            *slot = role;
        }
    }

    /// How many tokens there are, the edges included.
    pub(in crate::rules::ktlint::inline) fn len(&self) -> usize {
        self.tokens.len()
    }

    fn token(&self, i: usize) -> Token {
        self.tokens.get(i).copied().unwrap_or(Token {
            kind: Kind::Edge,
            start: self.text.len(),
            end: self.text.len(),
            is_in_string: false,
        })
    }

    /// What the token `i` is.
    pub(in crate::rules::ktlint::inline) fn kind(&self, i: usize) -> Kind {
        self.token(i).kind
    }

    /// The byte the token `i` starts at.
    pub(in crate::rules::ktlint::inline) fn start(&self, i: usize) -> usize {
        self.token(i).start
    }

    /// The byte after the token `i`.
    pub(in crate::rules::ktlint::inline) fn end(&self, i: usize) -> usize {
        self.token(i).end
    }

    /// Whether the token `i` lies in a string or in the code of its templates.
    pub(in crate::rules::ktlint::inline) fn is_in_string(&self, i: usize) -> bool {
        self.token(i).is_in_string
    }

    /// The text of the token `i`.
    pub(in crate::rules::ktlint::inline) fn text(&self, i: usize) -> &str {
        let token = self.token(i);
        self.text.get(token.start..token.end).unwrap_or_default()
    }

    /// The text from the token `from` up to and including the token `to`.
    pub(in crate::rules::ktlint::inline) fn text_between(&self, from: usize, to: usize) -> &str {
        self.text
            .get(self.start(from)..self.end(to))
            .unwrap_or_default()
    }

    /// The text of the token `i` when it is a symbol, or nothing.
    pub(in crate::rules::ktlint::inline) fn symbol(&self, i: usize) -> &str {
        self.text_if(i, Kind::Symbol)
    }

    /// The text of the token `i` when it is a hard keyword, or nothing.
    pub(in crate::rules::ktlint::inline) fn keyword(&self, i: usize) -> &str {
        self.text_if(i, Kind::Keyword)
    }

    /// The text of the token `i` when it is a name or a soft keyword, or nothing.
    pub(in crate::rules::ktlint::inline) fn word(&self, i: usize) -> &str {
        self.text_if(i, Kind::Word)
    }

    fn text_if(&self, i: usize, kind: Kind) -> &str {
        if self.kind(i) == kind {
            self.text(i)
        } else {
            ""
        }
    }

    /// The part the token `i` plays.
    pub(in crate::rules::ktlint::inline) fn role(&self, i: usize) -> Role {
        self.roles.get(i).copied().unwrap_or_default()
    }

    /// The other bracket of the pair `i` is in, or 0.
    pub(in crate::rules::ktlint::inline) fn partner(&self, i: usize) -> usize {
        self.partners.get(i).copied().unwrap_or_default()
    }

    /// The role of the bracket that the closing bracket `i` closes.
    pub(in crate::rules::ktlint::inline) fn role_of_opening(&self, i: usize) -> Role {
        match self.partner(i) {
            0 => Role::Plain,
            open => self.role(open),
        }
    }

    /// Whether the token `i` is a run of spaces.
    pub(in crate::rules::ktlint::inline) fn is_space(&self, i: usize) -> bool {
        self.kind(i) == Kind::Space
    }

    /// Whether the token `i` is a run of spaces with a line break.
    pub(in crate::rules::ktlint::inline) fn is_newline(&self, i: usize) -> bool {
        self.is_space(i) && self.text(i).contains('\n')
    }

    /// Whether the token `i` is a run of spaces without a line break.
    pub(in crate::rules::ktlint::inline) fn is_inline_space(&self, i: usize) -> bool {
        self.is_space(i) && !self.text(i).contains('\n')
    }

    /// Whether the token `i` is a comment.
    pub(in crate::rules::ktlint::inline) fn is_comment(&self, i: usize) -> bool {
        matches!(
            self.kind(i),
            Kind::LineComment | Kind::BlockComment | Kind::DocComment
        )
    }

    /// Whether the token `i` is neither a space nor a comment.
    pub(in crate::rules::ktlint::inline) fn is_code(&self, i: usize) -> bool {
        !self.is_space(i) && !self.is_comment(i)
    }

    /// The modifier list whose first token is `i`.
    pub(in crate::rules::ktlint::inline) fn modifier_list_at(
        &self,
        i: usize,
    ) -> Option<&ModifierList> {
        let index = self
            .modifier_lists
            .binary_search_by_key(&i, |list| list.first)
            .ok()?;
        self.modifier_lists.get(index)
    }

    /// The first token of code after `i`.
    pub(in crate::rules::ktlint::inline) fn next_code(&self, i: usize) -> usize {
        let mut next = i + 1;
        while !self.is_code(next) {
            next += 1;
        }
        next
    }

    /// The last token of code before `i`.
    pub(in crate::rules::ktlint::inline) fn previous_code(&self, i: usize) -> usize {
        let mut previous = i.saturating_sub(1);
        while !self.is_code(previous) {
            previous = previous.saturating_sub(1);
        }
        previous
    }

    /// The UTF-16 units of the line before the token `i`, spaces that hold a line break excluded.
    pub(in crate::rules::ktlint::inline) fn length_before(&self, i: usize) -> usize {
        self.length_of_line((0..i).rev())
    }

    /// The UTF-16 units from the token `i` to the end of its line.
    pub(in crate::rules::ktlint::inline) fn length_from(&self, i: usize) -> usize {
        self.length_of_line(i..self.len())
    }

    fn length_of_line(&self, tokens: impl Iterator<Item = usize>) -> usize {
        tokens
            .take_while(|i| !self.is_newline(*i))
            .map(|i| self.text(i).encode_utf16().count())
            .sum()
    }

    /// Whether the token `i` is a run of spaces that starts with a line break.
    pub(in crate::rules::ktlint::inline) fn starts_with_break(&self, i: usize) -> bool {
        self.is_newline(i) && self.text(i).trim_start_matches('\r').starts_with('\n')
    }

    /// Whether a line break lies between the tokens `from` and `to`.
    pub(in crate::rules::ktlint::inline) fn has_newline_between(
        &self,
        from: usize,
        to: usize,
    ) -> bool {
        (from + 1..to).any(|i| self.text(i).contains('\n'))
    }

    /// Whether an operand can end with the token `i`.
    pub(in crate::rules::ktlint::inline) fn ends_operand(&self, i: usize) -> bool {
        match self.kind(i) {
            Kind::Word => !matches!(self.role(i), Role::Infix | Role::Accessor),
            Kind::Literal | Kind::CloseQuote => true,
            Kind::Keyword => OPERAND_KEYWORDS.contains(&self.text(i)),
            Kind::LabelReference => {
                OPERAND_KEYWORDS.contains(&self.keyword(i - 1)) || self.symbol(i - 1) == ">"
            }
            Kind::Symbol => self.symbol_ends_operand(i),
            _ => false,
        }
    }

    fn symbol_ends_operand(&self, i: usize) -> bool {
        let symbol = self.text(i);
        if matches!(symbol, "++" | "--") {
            return self.role(i) != Role::Prefix;
        }
        let is_bracket_of_operand = !matches!(
            self.role_of_opening(i),
            Role::IfCondition
                | Role::Condition
                | Role::Block(_)
                | Role::Parameters
                | Role::AnnotationArguments
                | Role::TypeParameters(_)
        );
        let is_paired = !matches!(symbol, ">" | ")" | "]" | "}") || self.partner(i) != 0;
        OPERAND_SYMBOLS.contains(&symbol) && is_bracket_of_operand && is_paired
    }
}
