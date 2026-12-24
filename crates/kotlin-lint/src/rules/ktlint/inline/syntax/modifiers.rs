//! Finds the modifier lists: the annotations and modifiers in front of a declaration, a parameter or a type.

use super::outline::Outline;
use super::roles::Role;
use super::token::Kind;

/// Words that are modifiers when a declaration follows them.
const MODIFIERS: [&str; 28] = [
    "abstract",
    "actual",
    "annotation",
    "companion",
    "const",
    "crossinline",
    "data",
    "enum",
    "expect",
    "external",
    "final",
    "infix",
    "inline",
    "inner",
    "internal",
    "lateinit",
    "noinline",
    "open",
    "operator",
    "override",
    "private",
    "protected",
    "public",
    "sealed",
    "suspend",
    "tailrec",
    "value",
    "vararg",
];
/// Words that are modifiers of a type parameter or argument alone.
const TYPE_PARAMETER_MODIFIERS: [&str; 2] = ["out", "reified"];
/// Keywords that start a declaration a modifier list belongs to.
const DECLARATIONS: [&str; 7] = [
    "class",
    "fun",
    "interface",
    "object",
    "typealias",
    "val",
    "var",
];
/// Operators behind which a word is a name, not a modifier.
const OPERATORS_BEFORE_NAME: [&str; 23] = [
    "=", "+", "-", "*", "/", "%", "!", "!!", "&&", "||", "?:", "==", "!=", "===", "!==", "<=",
    ">=", "..", "..<", "+=", "-=", "*=", "/=",
];
/// The annotation target that stands for the whole file.
const FILE_TARGET: &str = "file";

/// One annotation or modifier.
#[derive(Clone, Copy, Debug)]
pub(in crate::rules::ktlint::inline) struct ModifierPart {
    /// Its last token.
    pub(in crate::rules::ktlint::inline) last: usize,
    /// Whether it is an annotation (`@Name` or `@[Name Name]`).
    pub(in crate::rules::ktlint::inline) is_annotation: bool,
    /// Whether it is a single annotation: `@Name`.
    pub(in crate::rules::ktlint::inline) is_single_annotation: bool,
}

/// The modifiers of one declaration, parameter or type.
#[derive(Clone, Debug)]
pub(in crate::rules::ktlint::inline) struct ModifierList {
    /// The first token.
    pub(in crate::rules::ktlint::inline) first: usize,
    /// The parts in order, at least one.
    pub(in crate::rules::ktlint::inline) parts: Vec<ModifierPart>,
    /// The first token of code behind the list.
    pub(in crate::rules::ktlint::inline) next: usize,
    /// Whether the list belongs to a type.
    pub(in crate::rules::ktlint::inline) is_of_type: bool,
}

/// What a modifier list may stand in front of, judged by what stands before it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Position {
    Type,
    Parameter,
    Statement,
    Expression,
}

/// Whether the word `i` is a modifier here rather than a name.
pub(super) fn is_modifier(outline: &Outline, i: usize) -> bool {
    let word = outline.word(i);
    if !MODIFIERS.contains(&word) || matches!(outline.symbol(i.saturating_sub(1)), "." | "?.") {
        return false;
    }
    let previous = outline.previous_code(i);
    let is_operand = OPERATORS_BEFORE_NAME.contains(&outline.symbol(previous))
        || matches!(outline.keyword(previous), "in" | "return" | "throw");
    let next = outline.next_code(i);
    if is_operand && word != "suspend" {
        return false;
    }
    if word == "value" {
        return outline.keyword(next) == "class";
    }
    let is_before_type = word == "suspend" && outline.symbol(next) == "(";
    let is_before_name = matches!(outline.kind(next), Kind::Word)
        || outline.symbol(next) == "@"
        || DECLARATIONS.contains(&outline.keyword(next));
    is_before_type || is_before_name
}

/// Finds every modifier list of `outline`.
pub(super) fn collect(outline: &mut Outline) {
    let mut lists: Vec<ModifierList> = Vec::new();
    let mut open: Vec<usize> = Vec::new();
    let mut covered = 0;
    for i in 1..outline.len() {
        if open.last().is_some_and(|last| outline.partner(*last) == i) {
            open.pop();
        }
        if outline.partner(i) > i {
            open.push(i);
            continue;
        }
        if i < covered || !outline.is_code(i) {
            continue;
        }
        let owner = open.last().copied().unwrap_or_default();
        let Some(list) = list_at(outline, i, owner) else {
            continue;
        };
        covered = list.parts.last().map_or(i, |part| part.last + 1);
        if is_attached(outline, &list, owner) {
            lists.push(list);
        }
    }
    outline.modifier_lists = lists;
}

fn list_at(outline: &Outline, first: usize, owner: usize) -> Option<ModifierList> {
    let is_in_angles = outline.role(owner).is_type_list();
    let mut parts = Vec::new();
    let mut i = first;
    loop {
        let next = outline.next_code(i);
        if starts_annotation(outline, i) {
            if outline.word(next) == FILE_TARGET
                && outline.role(outline.next_code(next)) == Role::TargetColon
            {
                return None;
            }
            let is_group = outline.symbol(next) == "["
                || (outline.role(outline.next_code(next)) == Role::TargetColon
                    && outline.symbol(outline.next_code(outline.next_code(next))) == "[");
            let after = outline.skip_annotation(i, false);
            parts.push(ModifierPart {
                last: outline.previous_code(after),
                is_annotation: true,
                is_single_annotation: !is_group,
            });
            i = after;
            continue;
        }
        let is_type_modifier = is_in_angles
            && (outline.keyword(i) == "in"
                || (TYPE_PARAMETER_MODIFIERS.contains(&outline.word(i))
                    && outline.kind(next) == Kind::Word));
        let is_fun_interface = outline.keyword(i) == "fun" && outline.keyword(next) == "interface";
        if !(is_modifier(outline, i) || is_type_modifier || is_fun_interface) {
            break;
        }
        parts.push(ModifierPart {
            last: i,
            is_annotation: false,
            is_single_annotation: false,
        });
        i = next;
    }
    if parts.is_empty() {
        return None;
    }
    Some(ModifierList {
        first,
        parts,
        next: i,
        is_of_type: position_of(outline, first, owner) == Position::Type,
    })
}

/// Whether the token `i` is the `@` of an annotation, not of a label.
fn starts_annotation(outline: &Outline, i: usize) -> bool {
    let is_label = outline.kind(i.saturating_sub(1)) == Kind::Word;
    outline.symbol(i) == "@" && !is_label
}

fn position_of(outline: &Outline, first: usize, owner: usize) -> Position {
    let previous = outline.previous_code(first);
    let is_first_or_later = previous == owner || outline.symbol(previous) == ",";
    match outline.role(owner) {
        Role::TypeParametersOfFunction | Role::TypeArguments | Role::CallTypeArguments
            if is_first_or_later =>
        {
            return Position::Type;
        }
        Role::Parameters | Role::KeywordParameters | Role::TypeParameters(_)
            if is_first_or_later =>
        {
            return Position::Parameter;
        }
        _ => {}
    }
    let is_function_type = outline.symbol(previous) == "->"
        && outline.role_of_opening(outline.previous_code(previous))
            == Role::TypeParametersOfFunction;
    let is_after_colon =
        outline.symbol(previous) == ":" && outline.role(previous) != Role::TargetColon;
    let is_type = is_function_type
        || is_after_colon
        || matches!(outline.symbol(previous), "!is" | "as?")
        || matches!(outline.keyword(previous), "is" | "as" | "fun");
    if is_type
        || is_aliased_type(outline, previous)
        || starts_grouped_type(outline, owner, previous)
    {
        return Position::Type;
    }
    let is_in_expression = matches!(outline.symbol(previous), "=" | "(" | "," | "?:")
        || matches!(outline.keyword(previous), "return" | "in" | "else");
    if is_in_expression {
        return Position::Expression;
    }
    Position::Statement
}

/// Whether `previous` is the `=` of a `typealias`.
fn is_aliased_type(outline: &Outline, previous: usize) -> bool {
    let mut name = outline.previous_code(previous);
    if outline.symbol(name) == ">" && outline.partner(name) != 0 {
        name = outline.previous_code(outline.partner(name));
    }
    outline.symbol(previous) == "=" && outline.keyword(outline.previous_code(name)) == "typealias"
}

/// Whether `previous` is the bracket of a type in brackets: `(suspend () -> Unit)?`.
fn starts_grouped_type(outline: &Outline, owner: usize, previous: usize) -> bool {
    let before = outline.previous_code(owner);
    let is_type_group = matches!(outline.symbol(before), ":" | "<" | "as?")
        || matches!(outline.keyword(before), "is" | "as");
    outline.role(owner) == Role::Group && previous == owner && is_type_group
}

/// Whether `list` belongs to a declaration, a parameter or a type and not to an expression.
fn is_attached(outline: &Outline, list: &ModifierList, owner: usize) -> bool {
    match position_of(outline, list.first, owner) {
        Position::Type | Position::Parameter => true,
        Position::Expression => false,
        Position::Statement => {
            let is_enum_entry =
                outline.role(owner) == Role::EnumBody && outline.kind(list.next) == Kind::Word;
            DECLARATIONS.contains(&outline.keyword(list.next))
                || outline.role(list.next) == Role::Accessor
                || matches!(outline.word(list.next), "constructor" | "init")
                || is_enum_entry
        }
    }
}
