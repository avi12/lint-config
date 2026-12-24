//! `context-receiver-wrapping` for `context(Type)` and `context-receiver-list-wrapping` for `context(name: Type)`.

use super::super::Scope;
use super::super::model::{Leaves, Owner, ParamList, width_of};

/// The two forms of a context.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Form {
    /// Types alone.
    Receivers,
    /// Named parameters.
    Parameters,
}

impl Form {
    fn of_list(list: &ParamList) -> Self {
        let has_receiver = list.params.iter().any(|param| param.name.is_none());
        if has_receiver {
            Self::Receivers
        } else {
            Self::Parameters
        }
    }

    /// What ktlint calls an entry of the list.
    fn noun(self) -> &'static str {
        match self {
            Self::Receivers => "context receiver",
            Self::Parameters => "context parameter",
        }
    }
}

pub(super) fn check_receivers(scope: &mut Scope<'_, '_>) {
    check(scope, Form::Receivers);
}

pub(super) fn check_parameters(scope: &mut Scope<'_, '_>) {
    check(scope, Form::Parameters);
}

fn check(scope: &mut Scope<'_, '_>, form: Form) {
    let model = scope.model;
    let contexts = model
        .lists
        .iter()
        .filter(|list| list.owner == Owner::Context);
    for list in contexts {
        let list_form = Form::of_list(list);
        if list_form == form {
            check_list(scope, list, form);
        }
        // ktlint runs both rules over the type arguments of a receiver
        if list_form == Form::Receivers || form == Form::Parameters {
            check_type_arguments(scope, list, form);
        }
    }
}

fn check_list(scope: &mut Scope<'_, '_>, list: &ParamList, form: Form) {
    let model = scope.model;
    let leaves = &model.leaves;
    let keyword = leaves
        .prev_code(list.range.start)
        .unwrap_or(list.range.start);
    if !is_parameter_type(scope, keyword, form) {
        let after = (list.range.end..leaves.len()).find(|&index| {
            let is_blank = leaves.is_white(index) && !leaves.is_line_break(index);
            !is_blank && !leaves.is_comment(index)
        });
        if let Some(after) = after.filter(|&after| !leaves.is_line_break(after)) {
            scope.flag(
                after,
                format!("Expected a newline after the {}", form.noun()),
            );
        }
    }
    let end = list.range.end;
    if !exceeds(scope, keyword, end, keyword) {
        return;
    }
    for param in &list.params {
        scope.flag(
            param.range.start,
            format!(
                "Newline expected before {} as max line length is violated",
                form.noun()
            ),
        );
    }
    scope.flag(
        end - 1,
        "Newline expected before closing parenthesis as max line length is violated",
    );
}

/// Whether the leaves `start..end` stand on one line, which is too long for them at the indent of `place`.
fn exceeds(scope: &Scope<'_, '_>, start: usize, end: usize, place: usize) -> bool {
    let leaves = &scope.model.leaves;
    let length = width_of(leaves.indent_of(place)) + leaves.width(start, end);
    !leaves.spans_lines(start, end) && length > scope.layout.max_line_length
}

/// Whether the context at `keyword` starts the type of a parameter, where it may share its line: of any parameter for
/// receivers, of a function's for parameters.
fn is_parameter_type(scope: &Scope<'_, '_>, keyword: usize, form: Form) -> bool {
    let model = scope.model;
    let is_type_of = |list: &ParamList| {
        list.owner.has_list()
            && list.params.iter().any(|param| {
                param
                    .of_type
                    .as_ref()
                    .is_some_and(|of_type| of_type.start == keyword)
            })
    };
    match form {
        Form::Receivers => model.lists.iter().any(is_type_of),
        Form::Parameters => model
            .functions
            .iter()
            .any(|function| is_type_of(&function.list)),
    }
}

fn check_type_arguments(scope: &mut Scope<'_, '_>, list: &ParamList, form: Form) {
    let leaves = &scope.model.leaves;
    for open in list
        .range
        .clone()
        .filter(|&index| leaves.is_text(index, "<"))
    {
        let Some(end) = leaves.type_arguments_end(open) else {
            continue;
        };
        if !exceeds(scope, type_start(leaves, open), end, open) {
            continue;
        }
        let mut cursor = leaves.next_code(open);
        while cursor + 1 < end {
            scope.flag(
                cursor,
                format!(
                    "Newline expected before {} type projection as max line length is violated",
                    form.noun()
                ),
            );
            let after = leaves.projection_end(cursor).unwrap_or(cursor + 1);
            cursor = leaves.next_code(leaves.code_at(after));
        }
        scope.flag(
            end - 1,
            "Newline expected before closing angle bracket as max line length is violated",
        );
    }
}

/// The first leaf of the qualified name before the `<` at `open`.
fn type_start(leaves: &Leaves, open: usize) -> usize {
    let mut start = leaves.prev_code(open).unwrap_or(open);
    while let Some(dot) = leaves
        .prev_code(start)
        .filter(|&before| leaves.is_text(before, "."))
    {
        start = leaves.prev_code(dot).unwrap_or(dot);
    }
    start
}
