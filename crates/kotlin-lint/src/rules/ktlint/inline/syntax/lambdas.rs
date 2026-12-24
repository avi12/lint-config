//! Finds the parameters of a lambda.

use super::outline::{Outline, ParameterList};
use super::roles::Role;
use super::token::Kind;

/// Records the parameters of the lambda that opens at `brace`: `{ a, (b, c): Pair<X, Y> ->`.
pub(super) fn mark_parameters(outline: &mut Outline, brace: usize) {
    let mut destructured: Vec<usize> = Vec::new();
    let first = outline.next_code(brace);
    let mut i = first;
    let arrow = loop {
        while outline.symbol(i) == "@" {
            i = outline.skip_annotation(i, true);
        }
        let close = outline.partner(i);
        let mut last = match (outline.kind(i), outline.symbol(i)) {
            (Kind::Word, _) => i,
            (_, "(") if close != 0 => {
                destructured.push(i);
                close
            }
            _ => return,
        };
        let mut after = outline.next_code(last);
        if outline.symbol(after) == ":" {
            last = outline.type_end(outline.next_code(after));
            after = outline.next_code(last);
        }
        match outline.symbol(after) {
            "," => i = outline.next_code(after),
            "->" => break after,
            _ => return,
        }
        if outline.symbol(i) == "->" {
            break i;
        }
    };
    for open in destructured {
        outline.set_role(open, Role::Destructuring);
    }
    outline.parameter_lists.push(ParameterList {
        open: first - 1,
        close: outline.previous_code(arrow) + 1,
    });
}
