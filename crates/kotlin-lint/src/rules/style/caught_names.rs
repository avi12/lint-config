//! What a catch block says by name alone: short templates, and the classes of the JDK.

use crate::source::SourceFile;

/// Whether a string of `text` holds `name` as a short template, which the grammar leaves as plain text.
pub(super) fn is_in_template(text: &str, name: &str) -> bool {
    text.split('$').skip(1).any(|after| {
        after.strip_prefix(name).is_some_and(|rest| {
            !rest.starts_with(|next: char| next.is_alphanumeric() || next == '_')
        })
    })
}

/// The `kotlin` names that are aliases of JDK classes.
const JDK_ALIASES: [&str; 16] = [
    "Error",
    "Exception",
    "RuntimeException",
    "IllegalArgumentException",
    "IllegalStateException",
    "IndexOutOfBoundsException",
    "UnsupportedOperationException",
    "ArithmeticException",
    "NumberFormatException",
    "NullPointerException",
    "ClassCastException",
    "AssertionError",
    "NoSuchElementException",
    "IOException",
    "FileNotFoundException",
    "EOFException",
];

/// Whether `name` is a class of the JDK: the gate runs detekt without one, so such a check resolves to nothing.
pub(super) fn is_jdk_type(file: &SourceFile, name: &str) -> bool {
    let is_imported = file.text.lines().any(|line| {
        line.strip_prefix("import java")
            .and_then(|rest| rest.rsplit('.').next())
            == Some(name)
    });
    is_imported || name.starts_with("java") || JDK_ALIASES.contains(&name)
}
