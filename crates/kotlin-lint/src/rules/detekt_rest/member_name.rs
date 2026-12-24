//! `MemberNameEqualsClassName`: a member called like the class or object that holds it.

use super::syntax;
use crate::config::Config;
use crate::finding::Tool;
use crate::rules::psi::{self, Kind, Psi, Tree};
use crate::rules::{Report, Rule};
use crate::source::SourceFile;

const RULE: &str = "MemberNameEqualsClassName";

/// Flags functions and properties named like their owner; a companion's factory functions may be.
pub(super) struct MemberNameEqualsClassName {
    is_override_ignored: bool,
}

impl MemberNameEqualsClassName {
    /// The rule with the config's `ignoreOverridden`.
    pub(super) fn new(config: &Config) -> Self {
        Self {
            is_override_ignored: config
                .detekt
                .rule(RULE)
                .is_none_or(|rule| rule.bool("ignoreOverridden", true)),
        }
    }

    /// The members of `body` that share `owner`'s name.
    fn namesakes<'t>(&self, body: Psi<'t>, owner: &str) -> impl Iterator<Item = Psi<'t>> {
        let wanted = owner.to_lowercase();
        let is_override_ignored = self.is_override_ignored;
        body.children().filter(move |member| {
            matches!(member.kind(), Kind::Fun | Kind::Property)
                && syntax::name_of(*member).is_some_and(|name| name.to_lowercase() == wanted)
                && !(is_override_ignored && syntax::has_modifier(*member, "override"))
        })
    }
}

/// Whether `node` is a class, an enum entry or a named object, which is not an interface or a companion.
fn is_owner(node: Psi<'_>) -> bool {
    match node.kind() {
        Kind::Class => node.child(Kind::InterfaceKeyword).is_none(),
        Kind::EnumEntry => true,
        Kind::ObjectDeclaration => {
            !node.is_in(Kind::ObjectLiteral) && !syntax::has_modifier(node, "companion")
        }
        _ => false,
    }
}

/// Whether syntax proves that `function` does not return `class`, so it is no factory of it.
fn is_no_factory(tree: &Tree, function: Psi<'_>, class: &str) -> bool {
    let return_type = function
        .children()
        .skip_while(|child| child.kind() != Kind::ValueParameterList)
        .find(|child| child.kind() == Kind::TypeReference);
    let Some(return_type) = return_type else {
        // A block body without a type returns `Unit`; of expressions only a literal's type is certain
        let value = function.child(Kind::Assign).and_then(Psi::next_code);
        return value
            .is_none_or(|value| matches!(value.kind(), Kind::Constant | Kind::StringTemplate));
    };
    let written = return_type.text();
    let plain = written.split('<').next().unwrap_or_default();
    let last = syntax::unquoted(plain.rsplit('.').next().unwrap_or_default().trim());
    let is_alias = tree
        .all(Kind::TypeAlias)
        .any(|alias| syntax::name_of(alias) == Some(last));
    written.ends_with('?') || (last != class && !is_alias)
}

impl Rule for MemberNameEqualsClassName {
    fn id(&self) -> &'static str {
        RULE
    }

    fn tool(&self) -> Tool {
        Tool::Detekt
    }

    fn check(&self, file: &SourceFile, report: &mut Report<'_>) {
        let Some(tree) = psi::tree_of(file) else {
            return;
        };
        for owner in tree.nodes().filter(|node| is_owner(*node)) {
            let (Some(name), Some(body)) = (syntax::name_of(owner), owner.child(Kind::ClassBody))
            else {
                continue;
            };
            let companions = body
                .children()
                .filter(|child| syntax::has_modifier(*child, "companion"))
                .filter_map(|companion| companion.child(Kind::ClassBody))
                .flat_map(|inner| self.namesakes(inner, name))
                .filter(|member| {
                    member.kind() == Kind::Property || is_no_factory(&tree, *member, name)
                });
            for member in self.namesakes(body, name).chain(companions) {
                report.report_at(
                    member.start(),
                    "A member is named after the class. This might result in confusion.",
                );
            }
        }
    }
}
