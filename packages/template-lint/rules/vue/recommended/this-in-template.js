import { getStaticPropertyName } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { JS_RESERVED_NAMES } from "#template-lint/src/support/vue/data/js-reserved.js";

const NON_IDENTIFIER_NAME = /^\d.*$|[^\w$]/u;

function neverVisitor({ context, getScopeStack }) {
  return {
    "VExpressionContainer MemberExpression > ThisExpression"(node) {
      const scopeStack = getScopeStack();
      if (!scopeStack) {
        return;
      }

      const propertyName = getStaticPropertyName(node.parent);
      const isAllowed =
        !propertyName ||
        scopeStack.nodes.some(variable => variable.name === propertyName) ||
        JS_RESERVED_NAMES.has(propertyName) ||
        NON_IDENTIFIER_NAME.test(propertyName);
      if (isAllowed) {
        return;
      }

      context.report({
        node,
        loc: node.loc,
        fix: fixer => fixer.replaceText(node.parent, propertyName),
        messageId: "unexpected"
      });
    }
  };
}

function alwaysVisitor({ context, getScopeStack }) {
  return {
    VExpressionContainer(node) {
      const scopeStack = getScopeStack();
      if (!scopeStack || node.parent.type === "VDirectiveKey" || !node.references) {
        return;
      }

      for (const reference of node.references) {
        if (scopeStack.nodes.some(variable => variable.name === reference.id.name)) {
          continue;
        }

        context.report({
          node: reference.id,
          loc: reference.id.loc,
          messageId: "expected",
          fix: fixer => fixer.insertTextBefore(reference.id, "this.")
        });
      }
    }
  };
}

/** eslint-plugin-vue's `vue/this-in-template` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow usage of `this` in template",
      categories: ["vue3-recommended", "vue2-recommended"],
      url: "https://eslint.vuejs.org/rules/this-in-template.html"
    },
    fixable: "code",
    schema: [
      {
        enum: ["always", "never"]
      }
    ],
    messages: {
      unexpected: "Unexpected usage of 'this'.",
      expected: "Expected 'this'."
    }
  },
  create(context) {
    const isAlways = context.options[0] === "always";
    let scopeStack = null;
    function getScopeStack() {
      return scopeStack;
    }
    const modeVisitor = isAlways
      ? alwaysVisitor({
          context,
          getScopeStack
        })
      : neverVisitor({
          context,
          getScopeStack
        });
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          scopeStack = {
            parent: scopeStack,
            nodes: scopeStack ? [...scopeStack.nodes] : []
          };
          for (const variable of node.variables ?? []) {
            const { id } = variable;
            if (scopeStack.nodes.every(existing => existing.name !== id.name)) {
              scopeStack.nodes.push(id);
            }
          }
        },
        "VElement:exit"() {
          scopeStack &&= scopeStack.parent;
        },
        ...modeVisitor
      }
    });
  }
};
