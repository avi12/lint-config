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

#[cfg(test)]
mod tests {
    use super::*;
    use super::parent_item; // flag
    use super::super::*; // flag

    mod nested {
        use super::*;
    }

    #[test]
    fn go() {
        super::top(); // flag
    }
}

#[cfg(all(test, windows))]
// the attributes and comments between the cfg and the module do not matter
#[allow(unused)]
mod windows_tests {
    use super::*;
}

mod production {
    use super::*; // flag
}

#[cfg(not(test))]
mod release {
    use super::*; // flag
}

use super::*; // flag
