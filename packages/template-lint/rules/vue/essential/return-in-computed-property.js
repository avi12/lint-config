import { executeOnFunctionsWithoutReturn } from "#template-lint/src/support/vue/ast/function-returns.js";
import {
  getComputedProperties,
  getGetterBodyFromComputedFunction
} from "#template-lint/src/support/vue/component/component-options.js";
import { iterateVueCalls } from "#template-lint/src/support/vue/component/composition-api-references.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/return-in-computed-property`: a computed getter that can end without returning */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce that a return statement is present in computed property",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          treatUndefinedAsUnspecified: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      expectedReturnInFunction: "Expected to return a value in computed function.",
      expectedReturnInProperty: 'Expected to return a value in "{{name}}" computed property.'
    }
  },
  create(context) {
    const treatUndefinedAsUnspecified = context.options[0]?.treatUndefinedAsUnspecified !== false;
    const computedProperties = new Set();
    const computedFunctionNodes = [];
    return compositingVisitors(
      {
        Program() {
          for (const { node } of iterateVueCalls({
            context,
            names: ["computed"]
          })) {
            const getter = node.type === "CallExpression" ? getGetterBodyFromComputedFunction(node) : null;
            if (getter) {
              computedFunctionNodes.push(getter);
            }
          }
        }
      },
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(object) {
            for (const computedProperty of getComputedProperties(object)) {
              computedProperties.add(computedProperty);
            }
          }
        }
      }),
      executeOnFunctionsWithoutReturn({
        treatUndefinedAsUnspecified,
        callback(node) {
          for (const { key, value } of computedProperties) {
            if (value?.parent === node) {
              context.report({
                node,
                messageId: "expectedReturnInProperty",
                data: {
                  name: key || "Unknown"
                }
              });
            }
          }

          if (computedFunctionNodes.includes(node)) {
            context.report({
              node,
              messageId: "expectedReturnInFunction"
            });
          }
        }
      })
    );
  }
};
