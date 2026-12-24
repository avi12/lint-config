//! Rules about annotations and comments.

mod annotation_lists;
mod annotations;
mod comments;

pub(super) use annotations::check as check_annotations;
pub(super) use comments::{check_block_comments, check_docs};
