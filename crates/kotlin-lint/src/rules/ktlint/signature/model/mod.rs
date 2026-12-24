//! What the rules of this family read of a file: its leaves and the headers found among them.

mod binding;
mod classes;
mod functions;
mod leaves;
mod lexer;
mod modifiers;
mod params;
mod types;

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use crate::source::SourceFile;

pub(super) use classes::{Class, Supertype, TypeBody};
pub(super) use functions::{Body, Function, Property};
pub(super) use leaves::{Kind, Leaves, width_of};
pub(super) use modifiers::{Modifier, Modifiers, Part};
pub(super) use params::{Owner, ParamList};

/// The headers of one file.
pub(super) struct Model {
    /// The file as leaves.
    pub(super) leaves: Leaves,
    /// Every modifier list, in order.
    pub(super) modifiers: Vec<Modifiers>,
    /// Every function.
    pub(super) functions: Vec<Function>,
    /// Every class and interface.
    pub(super) classes: Vec<Class>,
    /// Every body of a type.
    pub(super) bodies: Vec<TypeBody>,
    /// Every property.
    pub(super) properties: Vec<Property>,
    /// Every parameter list, those of the functions and classes included.
    pub(super) lists: Vec<ParamList>,
    /// The `(` of every constructor call that is no expression: of a supertype or an enum entry.
    pub(super) constructor_calls: HashSet<usize>,
}

thread_local! {
    /// The model of the last file, as the rules run one after another over the same one.
    static LAST: RefCell<Option<Rc<Model>>> = const { RefCell::new(None) };
}

impl Model {
    /// The model of `file`, read once for all the rules.
    pub(super) fn read_once(file: &SourceFile) -> Rc<Self> {
        LAST.with(|cell| {
            let known = cell
                .borrow()
                .as_ref()
                .filter(|model| model.leaves.source() == file.text)
                .map(Rc::clone);
            known.unwrap_or_else(|| {
                let model = Rc::new(Self::read(file));
                cell.replace(Some(Rc::clone(&model)));
                model
            })
        })
    }

    fn read(file: &SourceFile) -> Self {
        let leaves = Leaves::new(&file.text);
        let modifiers = modifiers::find(&leaves);
        let mut model = Self {
            leaves,
            modifiers,
            functions: Vec::new(),
            classes: Vec::new(),
            bodies: Vec::new(),
            properties: Vec::new(),
            lists: Vec::new(),
            constructor_calls: HashSet::new(),
        };
        let mut primary = HashSet::new();
        for index in 0..model.leaves.len() {
            match model.leaves.kind(index) {
                Some(Kind::Word) => model.read_word(file, index, &mut primary),
                Some(Kind::Punct) => model.read_mark(index),
                _ => {}
            }
        }
        model.add_contexts();
        model
    }

    /// Reads what the keyword at `index` starts; `primary` holds the `(` of the primary constructors so far.
    fn read_word(&mut self, file: &SourceFile, index: usize, primary: &mut HashSet<usize>) {
        match self.leaves.text(index) {
            "fun" => {
                let function = self.read_function(file, index);
                self.lists
                    .extend(function.iter().map(|found| found.list.clone()));
                self.functions.extend(function);
            }
            "class" | "interface" => primary.extend(self.add_class(index)),
            "object" => {
                let (supertypes, body) = self.read_object(index);
                self.constructor_calls
                    .extend(supertypes.iter().filter_map(|entry| entry.arguments));
                self.bodies.extend(body);
            }
            "val" | "var" => {
                let outer = self.leaves.outer(index);
                if !outer.is_some_and(|open| primary.contains(&open)) {
                    let property = self.read_property(index);
                    self.properties.extend(property);
                }
            }
            "constructor" | "set" | "catch" => {
                if !primary.contains(&self.leaves.next_code(index)) {
                    self.add_plain_list(index);
                }
            }
            "for" => {
                let variable = self.read_loop_variable(self.leaves.next_code(index));
                self.lists.extend(variable);
            }
            _ => {}
        }
    }

    /// Adds the class at `keyword`; the `(` of its primary constructor comes back.
    fn add_class(&mut self, keyword: usize) -> Option<usize> {
        let class = self.read_class(keyword)?;
        self.lists.extend(class.list.clone());
        if let Some(open) = class.body {
            self.bodies.push(TypeBody {
                open,
                declaration: Some(class.range.start),
            });
            let is_enum = self
                .modifiers_before(keyword)
                .is_some_and(|modifiers| modifiers.has_word(&self.leaves, "enum"));
            if is_enum {
                self.add_enum_entries(open);
            }
        }
        self.constructor_calls
            .extend(class.supertypes.iter().filter_map(|entry| entry.arguments));
        let open = class.list.as_ref().map(|list| list.range.start);
        self.classes.push(class);
        open
    }

    /// Adds the parameters of a secondary constructor, a setter or a `catch`.
    fn add_plain_list(&mut self, keyword: usize) {
        let leaves = &self.leaves;
        let open = leaves.next_code(keyword);
        let is_member = keyword > 0
            && [".", "?."]
                .iter()
                .any(|dot| leaves.is_text(keyword - 1, dot));
        let is_call = leaves.is_text(keyword, "set") && !is_setter(leaves, open);
        if !leaves.is_text(open, "(") || is_member || is_call {
            return;
        }
        let mut list = self.read_params(open, Owner::Declaration);
        if leaves.is_text(keyword, "set") {
            // unlike any other, the parameter of a setter leaves the comments after it alone
            for param in list.iter_mut().flat_map(|list| &mut list.params) {
                let before = leaves.prev_code(param.range.end);
                param.range.end = before.map_or(param.range.end, |before| before + 1);
            }
        }
        self.lists.extend(list);
    }

    /// Adds the parameters that a `{` or a `(` starts.
    fn read_mark(&mut self, index: usize) {
        let leaves = &self.leaves;
        let list = match leaves.text(index) {
            "{" => self.read_lambda_params(index),
            "(" => {
                let has_arrow = leaves
                    .partner(index)
                    .is_some_and(|close| leaves.is_text(leaves.next_code(close), "->"));
                (has_arrow && self.is_function_type(index))
                    .then(|| self.read_params(index, Owner::FunctionType))
                    .flatten()
            }
            _ => None,
        };
        self.lists.extend(list);
    }

    fn add_contexts(&mut self) {
        let found: Vec<ParamList> = self
            .modifiers
            .iter()
            .flat_map(|list| &list.entries)
            .filter(|entry| entry.part == Part::Context)
            .filter_map(|entry| {
                self.read_params(self.leaves.next_code(entry.start), Owner::Context)
            })
            .collect();
        self.lists.extend(found);
    }

    /// The modifier list that starts at `index`.
    pub(super) fn modifiers_at(&self, index: usize) -> Option<&Modifiers> {
        let place = self.modifiers.partition_point(|list| list.start < index);
        self.modifiers.get(place).filter(|list| list.start == index)
    }

    /// The modifier list that belongs to the code leaf `index`.
    pub(super) fn modifiers_before(&self, index: usize) -> Option<&Modifiers> {
        let place = self.modifiers.partition_point(|list| list.next < index);
        self.modifiers.get(place).filter(|list| list.next == index)
    }
}

/// Whether the `(` at `open` holds the one parameter of a setter, whose body follows.
fn is_setter(leaves: &Leaves, open: usize) -> bool {
    let Some(close) = leaves.partner(open) else {
        return false;
    };
    let after_name = leaves.next_code(leaves.next_code(open));
    let after = leaves.next_code(close);
    let has_one_name =
        after_name == close || leaves.is_text(after_name, ":") || leaves.is_text(after_name, ",");
    has_one_name
        && ["{", "=", ":"]
            .iter()
            .any(|mark| leaves.is_text(after, mark))
}
