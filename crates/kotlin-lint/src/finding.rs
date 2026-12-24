//! One finding, and how the two report formats print it.

use std::fmt;

/// Which tool's rule set, and so which report format, a rule belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// The formatting rules ktlint owns; printed as `message (standard:rule)`.
    Ktlint,
    /// The code-smell rules detekt owns; printed as `message [Rule]`.
    Detekt,
}

/// A rule's verdict on one place in one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The file as it was given on the command line.
    pub path: String,
    /// One-based line.
    pub line: usize,
    /// One-based column, counted in UTF-16 units as the replaced tools do.
    pub column: usize,
    /// The tool whose format prints it.
    pub tool: Tool,
    /// The rule's name, as the tool it replaces spells it.
    pub rule: &'static str,
    /// What is wrong, in the replaced tool's words.
    pub message: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            path,
            line,
            column,
            tool,
            rule,
            message,
        } = self;
        match tool {
            Tool::Ktlint => write!(out, "{path}:{line}:{column}: {message} (standard:{rule})"),
            Tool::Detekt => write!(out, "{path}:{line}:{column}: {message} [{rule}]"),
        }
    }
}
