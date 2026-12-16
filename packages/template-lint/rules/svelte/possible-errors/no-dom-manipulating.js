import { getPropertyName } from "@eslint-community/eslint-utils";

import { findVariable, getNodeName } from "#template-lint/src/support/svelte/ast-utils.js";

const DOM_MANIPULATING_METHODS = new Set([
  "appendChild",
  "insertBefore",
  "normalize",
  "removeChild",
  "replaceChild",
  "after",
  "append",
  "before",
  "insertAdjacentElement",
  "insertAdjacentHTML",
  "insertAdjacentText",
  "prepend",
  "remove",
  "replaceChildren",
  "replaceWith"
]);
const DOM_MANIPULATING_PROPERTIES = new Set(["textContent", "innerHTML", "outerHTML", "innerText", "outerText"]);
const TOP_LEVEL_SCOPES = new Set(["module", "global"]);

function isHtmlElement(node) {
  return node.kind === "html" || (node.kind === "special" && getNodeName(node) === "svelte:element");
}

function isManipulation({ parent, target, name }) {
  if (parent.type === "CallExpression") {
    return parent.callee === target && DOM_MANIPULATING_METHODS.has(name);
  }

  if (parent.type === "AssignmentExpression") {
    return parent.left === target && DOM_MANIPULATING_PROPERTIES.has(name);
  }

  return false;
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      disallowManipulateDOM:
        "Don't manipulate the DOM directly. The Svelte runtime can get confused if there is a difference between the actual DOM and the DOM expected by the Svelte runtime."
    }
  },
  create(context) {
    const domVariables = new Set();

    function verifyIdentifier(node) {
      const member = node.parent;
      if (member?.type !== "MemberExpression" || member.object !== node) {
        return;
      }

      const name = getPropertyName(member);
      if (!name) {
        return;
      }

      let target = member;
      while (target.parent?.type === "ChainExpression") {
        target = target.parent;
      }

      const { parent } = target;
      if (
        !parent ||
        !isManipulation({
          parent,
          target,
          name
        })
      ) {
        return;
      }

      context.report({
        node: member,
        messageId: "disallowManipulateDOM"
      });
    }

    return {
      "SvelteDirective[kind='Binding']"(node) {
        const isThisBinding = node.key.name.name === "this" && node.expression?.type === "Identifier";
        if (!isThisBinding) {
          return;
        }

        const element = node.parent.parent;
        if (element.type !== "SvelteElement" || !isHtmlElement(element)) {
          return;
        }

        const variable = findVariable({
          context,
          node: node.expression
        });
        if (!variable || !TOP_LEVEL_SCOPES.has(variable.scope.type)) {
          return;
        }

        domVariables.add(variable);
      },
      "Program:exit"() {
        for (const variable of domVariables) {
          for (const reference of variable.references) {
            verifyIdentifier(reference.identifier);
          }
        }
      }
    };
  }
};
