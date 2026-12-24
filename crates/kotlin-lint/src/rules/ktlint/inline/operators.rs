//! `nullable-type-spacing`.

use super::Sink;
use super::syntax::{Outline, Role};

/// No space before the `?` of a type.
pub(super) fn nullable_type_spacing(outline: &Outline, sink: &mut Sink) {
    for i in 1..outline.len() {
        let is_mark = outline.symbol(i) == "?" || outline.role(i) == Role::NullableDot;
        if is_mark && outline.is_space(i - 1) {
            sink.add(outline.start(i - 1), "Unexpected whitespace");
        }
    }
}
