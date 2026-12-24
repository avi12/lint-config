//! One named declaration of a file, as the naming rules see it.

use tree_sitter::Node;

use crate::source::SourceFile;

/// What a declaration is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Class,
    Interface,
    Enum,
    Annotation,
    Object,
    Function,
    Property,
    PrimaryParameter,
    FunctionParameter,
    SecondaryParameter,
    EnumEntry,
    TypeAlias,
}

impl Kind {
    /// A class, interface, enum, annotation class or object.
    pub(super) fn is_class_like(self) -> bool {
        matches!(
            self,
            Self::Class | Self::Interface | Self::Enum | Self::Annotation | Self::Object
        )
    }
}

/// Where a declaration sits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Owner {
    File,
    Class,
    Object,
    Local,
}

/// Facts about a declaration that are true or false: its modifier keywords and a few more.
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Flags(u16);

impl Flags {
    pub(super) const PRIVATE: u16 = 1;
    pub(super) const OVERRIDE: u16 = 1 << 1;
    pub(super) const CONST: u16 = 1 << 2;
    pub(super) const ANNOTATION: u16 = 1 << 3;
    pub(super) const ENUM: u16 = 1 << 4;
    pub(super) const IN_OVERRIDE: u16 = 1 << 6;

    pub(super) fn has(self, flag: u16) -> bool {
        self.0 & flag != 0
    }

    pub(super) fn set(&mut self, flag: u16) {
        self.0 |= flag;
    }
}

/// One named declaration.
pub(super) struct Declaration<'t> {
    pub(super) kind: Kind,
    /// The whole declaration (a parameter's start includes its modifiers).
    pub(super) node: Node<'t>,
    pub(super) name: Node<'t>,
    pub(super) owner: Owner,
    pub(super) flags: Flags,
    /// The nearest class or object around the declaration, if it has a name.
    pub(super) class_name: Option<&'t str>,
}

impl Declaration<'_> {
    pub(super) fn is_private(&self) -> bool {
        self.flags.has(Flags::PRIVATE)
    }

    pub(super) fn is_override(&self) -> bool {
        self.flags.has(Flags::OVERRIDE)
    }

    pub(super) fn is_const(&self) -> bool {
        self.flags.has(Flags::CONST)
    }

    /// Whether the function around a parameter is `override`.
    pub(super) fn is_in_override(&self) -> bool {
        self.flags.has(Flags::IN_OVERRIDE)
    }

    /// The name as written, backticks included.
    pub(super) fn text<'f>(&self, file: &'f SourceFile) -> &'f str {
        file.text_of(self.name)
    }

    /// The name without backticks.
    pub(super) fn plain<'f>(&self, file: &'f SourceFile) -> &'f str {
        strip_backticks(self.text(file))
    }
}

/// `name` without the backticks around it.
pub(super) fn strip_backticks(name: &str) -> &str {
    name.strip_prefix('`')
        .and_then(|rest| rest.strip_suffix('`'))
        .unwrap_or(name)
}
