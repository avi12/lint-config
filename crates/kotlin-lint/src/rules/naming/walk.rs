//! The named declarations of a file with the context the naming rules ask about: who owns them,
//! their modifiers and the class around them.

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
    pub(super) const GETTER: u16 = 1 << 7;
    pub(super) const VAL: u16 = 1 << 8;

    fn has(self, flag: u16) -> bool {
        self.0 & flag != 0
    }

    fn set(&mut self, flag: u16) {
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
    flags: Flags,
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

    pub(super) fn has_getter(&self) -> bool {
        self.flags.has(Flags::GETTER)
    }

    pub(super) fn is_val(&self) -> bool {
        self.flags.has(Flags::VAL)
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

/// Every named declaration of `file`, in source order.
pub(super) fn declarations(file: &SourceFile) -> Vec<Declaration<'_>> {
    let mut found = Vec::new();
    let context = Context {
        owner: Owner::File,
        class_name: None,
        is_in_override: false,
    };
    visit(file, file.root(), context, &mut found);
    found
}

#[derive(Clone, Copy)]
struct Context<'t> {
    owner: Owner,
    class_name: Option<&'t str>,
    is_in_override: bool,
}

fn visit<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    match node.kind() {
        "class_declaration" => visit_class(file, node, context, found),
        "object_declaration" | "companion_object" => visit_object(file, node, context, found),
        "object_literal" => visit_children(
            file,
            node,
            Context {
                owner: Owner::Object,
                ..context
            },
            found,
        ),
        "function_declaration" => visit_function(file, node, context, found),
        "secondary_constructor" => visit_secondary(file, node, context, found),
        "property_declaration" => visit_property(file, node, context, found),
        "enum_entry" => visit_enum_entry(file, node, context, found),
        "type_alias" => {
            if let Some(name) = name_of(node) {
                found.push(base(file, Kind::TypeAlias, node, name, context));
            }
        }
        "lambda_literal" | "anonymous_initializer" | "anonymous_function" => {
            visit_children(
                file,
                node,
                Context {
                    owner: Owner::Local,
                    ..context
                },
                found,
            );
        }
        _ => visit_children(file, node, context, found),
    }
}

fn visit_children<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        visit(file, child, context, found);
    }
}

fn base<'t>(
    file: &SourceFile,
    kind: Kind,
    node: Node<'t>,
    name: Node<'t>,
    context: Context<'t>,
) -> Declaration<'t> {
    Declaration {
        kind,
        node,
        name,
        owner: context.owner,
        flags: flags_of(file, node, context.is_in_override),
        class_name: context.class_name,
    }
}

fn name_of(node: Node<'_>) -> Option<Node<'_>> {
    node.child_by_field_name("name").or_else(|| {
        let mut cursor = node.walk();
        node.children(&mut cursor)
            .find(|child| child.kind() == "identifier")
    })
}

fn first_child_of_kind<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| child.kind() == kind)
}

fn has_token(node: Node<'_>, token: &str) -> bool {
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .any(|child| child.kind() == token)
}

fn modifiers_of(file: &SourceFile, node: Node<'_>) -> Flags {
    let mut modifiers = Flags::default();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "modifiers" || child.kind() == "parameter_modifiers" {
            collect_modifiers(file, child, &mut modifiers);
        }
    }
    modifiers
}

fn collect_modifiers(file: &SourceFile, node: Node<'_>, modifiers: &mut Flags) {
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.child_count() > 0 {
            if child.kind() != "annotation" {
                collect_modifiers(file, child, modifiers);
            }
            continue;
        }
        match file.text_of(child) {
            "private" => modifiers.set(Flags::PRIVATE),
            "override" => modifiers.set(Flags::OVERRIDE),
            "const" => modifiers.set(Flags::CONST),
            "annotation" => modifiers.set(Flags::ANNOTATION),
            "enum" => modifiers.set(Flags::ENUM),
            _ => {}
        }
    }
}

fn flags_of(file: &SourceFile, node: Node<'_>, is_in_override: bool) -> Flags {
    let mut flags = modifiers_of(file, node);
    if is_in_override {
        flags.set(Flags::IN_OVERRIDE);
    }
    flags
}

fn class_kind(file: &SourceFile, node: Node<'_>) -> Kind {
    let modifiers = modifiers_of(file, node);
    let mut cursor = node.walk();
    let is_interface = node
        .children(&mut cursor)
        .any(|child| child.kind() == "interface");
    match (
        is_interface,
        modifiers.has(Flags::ENUM),
        modifiers.has(Flags::ANNOTATION),
    ) {
        (true, ..) => Kind::Interface,
        (_, true, _) => Kind::Enum,
        (_, _, true) => Kind::Annotation,
        _ => Kind::Class,
    }
}

fn visit_class<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    let name = name_of(node);
    if let Some(name) = name {
        found.push(base(file, class_kind(file, node), node, name, context));
    }
    let inner = Context {
        owner: Owner::Class,
        class_name: name
            .map(|identifier| file.text_of(identifier))
            .or(context.class_name),
        is_in_override: false,
    };
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "primary_constructor" {
            visit_primary(file, child, inner, found);
        } else {
            visit(file, child, inner, found);
        }
    }
}

fn visit_primary<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    let mut cursor = node.walk();
    for list in node.children(&mut cursor) {
        let mut inner = list.walk();
        for parameter in list.children(&mut inner) {
            if parameter.kind() != "class_parameter" {
                continue;
            }
            let Some(name) = first_child_of_kind(parameter, "identifier") else {
                continue;
            };
            found.push(base(file, Kind::PrimaryParameter, parameter, name, context));
        }
    }
}

fn visit_object<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    let name = name_of(node);
    if let Some(name) = name {
        found.push(base(file, Kind::Object, node, name, context));
    }
    let inner = Context {
        owner: Owner::Object,
        class_name: name
            .map(|identifier| file.text_of(identifier))
            .or(context.class_name),
        is_in_override: false,
    };
    visit_children(file, node, inner, found);
}

fn visit_enum_entry<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    if let Some(name) = name_of(node) {
        found.push(base(file, Kind::EnumEntry, node, name, context));
    }
    visit_children(
        file,
        node,
        Context {
            owner: Owner::Class,
            ..context
        },
        found,
    );
}

fn visit_function<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    let is_override = modifiers_of(file, node).has(Flags::OVERRIDE);
    if let Some(name) = name_of(node) {
        found.push(base(file, Kind::Function, node, name, context));
    }
    let inner = Context {
        owner: Owner::Local,
        is_in_override: is_override,
        ..context
    };
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "function_value_parameters" {
            visit_parameters(file, child, Kind::FunctionParameter, inner, found);
        } else {
            visit(file, child, inner, found);
        }
    }
}

fn visit_secondary<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    let inner = Context {
        owner: Owner::Local,
        ..context
    };
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if child.kind() == "function_value_parameters" {
            visit_parameters(file, child, Kind::SecondaryParameter, inner, found);
        } else {
            visit(file, child, inner, found);
        }
    }
}

fn visit_parameters<'t>(
    file: &'t SourceFile,
    list: Node<'t>,
    kind: Kind,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    let mut cursor = list.walk();
    let mut start = None;
    for child in list.children(&mut cursor) {
        match child.kind() {
            "parameter_modifiers" => start = Some(child),
            "parameter" => {
                if let Some(name) = first_child_of_kind(child, "identifier") {
                    let mut declaration = base(file, kind, child, name, context);
                    declaration.flags = flags_of(file, child, context.is_in_override);
                    if let Some(modifiers) = start {
                        declaration.node = modifiers;
                    }
                    found.push(declaration);
                }
                start = None;
            }
            _ => visit(file, child, context, found),
        }
    }
}

fn visit_property<'t>(
    file: &'t SourceFile,
    node: Node<'t>,
    context: Context<'t>,
    found: &mut Vec<Declaration<'t>>,
) {
    if let Some(variable) = first_child_of_kind(node, "variable_declaration")
        && let Some(name) = first_child_of_kind(variable, "identifier")
    {
        let mut declaration = base(file, Kind::Property, node, name, context);
        if first_child_of_kind(node, "getter").is_some() {
            declaration.flags.set(Flags::GETTER);
        }
        if has_token(node, "val") {
            declaration.flags.set(Flags::VAL);
        }
        found.push(declaration);
    }
    visit_children(
        file,
        node,
        Context {
            owner: Owner::Local,
            ..context
        },
        found,
    );
}
