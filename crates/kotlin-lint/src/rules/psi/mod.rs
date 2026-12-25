//! Kotlin's own view of a file. ktlint's rules are defined on that tree node by node, so they need the
//! nodes, the comments and the white space exactly where Kotlin's parser puts them; tree-sitter's differ in names,
//! nesting and in what it misreads.

mod build;
mod declaration;
mod kind;
mod lexer;
mod parser;
mod tree;

use std::cell::RefCell;
use std::rc::Rc;

pub(in crate::rules) use declaration::unquoted;
pub(in crate::rules) use kind::Kind;
pub(in crate::rules) use tree::{Psi, Tree};

use crate::source::SourceFile;

/// The extension of a Kotlin script, whose top level is a list of statements.
const SCRIPT_EXTENSION: &str = ".kts";

/// Whether the file at `path` is a Kotlin script.
pub(crate) fn is_script(path: &str) -> bool {
    path.ends_with(SCRIPT_EXTENSION)
}

/// The last file a thread looked at: the rules run one after another over the same one.
struct Latest {
    is_script: bool,
    /// The text of a file that does not parse, for which there is no tree.
    unparsed: String,
    tree: Option<Rc<Tree>>,
}

thread_local! {
    static LATEST: RefCell<Option<Latest>> = const { RefCell::new(None) };
}

/// The tree of `file`; `None` when it is not valid Kotlin, where ktlint reports the syntax error alone.
pub(in crate::rules) fn tree_of(file: &SourceFile) -> Option<Rc<Tree>> {
    let is_script = is_script(&file.path);
    LATEST.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some(latest) = slot.as_ref() {
            let text = latest
                .tree
                .as_ref()
                .map_or(latest.unparsed.as_str(), |tree| tree.text());
            if latest.is_script == is_script && text == file.text {
                return latest.tree.clone();
            }
        }
        let tree = parser::parse(&file.text, is_script).map(Rc::new);
        let unparsed = if tree.is_some() {
            String::new()
        } else {
            file.text.clone()
        };
        *slot = Some(Latest {
            is_script,
            unparsed,
            tree: tree.clone(),
        });
        tree
    })
}
