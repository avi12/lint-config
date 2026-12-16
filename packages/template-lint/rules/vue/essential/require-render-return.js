import { executeOnFunctionsWithoutReturn } from "#template-lint/src/support/vue/ast/function-returns.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/require-render-return`: a component `render` that can end without returning */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce render function to always return value",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      expectedReturn: "Expected to return a value in render function."
    }
  },
  create(context) {
    const renderFunctions = new Map();
    return compositingVisitors(
      defineVueVisitor({
        context,
        visitor: {
          onRenderFunctionEnter(node) {
            renderFunctions.set(node, node.parent.key);
          }
        }
      }),
      executeOnFunctionsWithoutReturn({
        treatUndefinedAsUnspecified: true,
        callback(node) {
          const key = renderFunctions.get(node);
          if (key) {
            context.report({
              node: key,
              messageId: "expectedReturn"
            });
          }
        }
      })
    );
  }
};
