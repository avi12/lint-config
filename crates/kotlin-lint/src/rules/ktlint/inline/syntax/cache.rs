//! The outline of the file a thread is linting, built once for all the rules.

use std::cell::RefCell;

use super::outline::Outline;

thread_local! {
    /// The last file's outline alone: rules run file by file on a thread.
    static LAST: RefCell<Option<Outline>> = const { RefCell::new(None) };
}

/// Calls `read` with the outline of `text`.
pub(in crate::rules::ktlint::inline) fn with_outline<T>(
    text: &str,
    read: impl FnOnce(&Outline) -> T,
) -> T {
    LAST.with(|cell| {
        let mut last = cell.borrow_mut();
        let kept = last.take().filter(|outline| outline.text == text);
        let outline = last.insert(kept.unwrap_or_else(|| Outline::new(text)));
        read(outline)
    })
}
