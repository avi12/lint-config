use crate::helper::run;
use super::parent_item; // flag

mod inner {
    pub fn go() {
        super::top(); // flag
        crate::top();
    }
}

pub(super) struct Shared;

pub(super) fn visible_to_parent() {}

pub(in super::shared) fn climbing_visibility() {} // flag
