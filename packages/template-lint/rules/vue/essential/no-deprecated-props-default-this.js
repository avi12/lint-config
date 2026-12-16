import { findProperty } from "#template-lint/src/support/vue/ast/ast.js";
import { getComponentPropsFromOptions } from "#template-lint/src/support/vue/component/component-definitions.js";
import { defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

function isFunctionIdentifier(node) {
  return node !== null && node.type === "Identifier" && node.name === "Function";
}

function hasFunctionType(node) {
  return isFunctionIdentifier(node) || (node.type === "ArrayExpression" && node.elements.some(isFunctionIdentifier));
}

/** eslint-plugin-vue's `vue/no-deprecated-props-default-this`: `this` inside a prop's default factory */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow deprecated `this` access in props default function (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      deprecated: "Props default value factory functions no longer have access to `this`."
    }
  },
  create(context) {
    const propsDefault = new Set();
    let scopeStack = null;
    function onFunctionEnter(node) {
      if (node.type === "ArrowFunctionExpression") {
        return;
      }

      if (scopeStack) {
        scopeStack = {
          upper: scopeStack,
          node,
          isPropDefault: false
        };
      } else if (node.type === "FunctionExpression" && propsDefault.has(node)) {
        scopeStack = {
          upper: scopeStack,
          node,
          isPropDefault: true
        };
      }
    }

    function onFunctionExit(node) {
      if (scopeStack && scopeStack.node === node) {
        scopeStack = scopeStack.upper;
      }
    }

    return defineVueVisitor({
      context,
      visitor: {
        onVueObjectEnter(node) {
          for (const prop of getComponentPropsFromOptions(node)) {
            if (prop.type !== "object" || prop.value.type !== "ObjectExpression") {
              continue;
            }

            const defaultProperty = findProperty({
              node: prop.value,
              name: "default"
            });
            if (!defaultProperty) {
              continue;
            }

            const type = findProperty({
              node: prop.value,
              name: "type"
            });
            const isFactory =
              !(type && hasFunctionType(type.value)) && defaultProperty.value.type === "FunctionExpression";
            if (isFactory) {
              propsDefault.add(defaultProperty.value);
            }
          }
        },
        ":function": onFunctionEnter,
        ":function:exit": onFunctionExit,
        ThisExpression(node) {
          if (scopeStack?.isPropDefault) {
            context.report({
              node,
              messageId: "deprecated"
            });
          }
        }
      }
    });
  }
};
