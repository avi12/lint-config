import { findProperty } from "#template-lint/src/support/vue/ast/ast.js";
import { iterateWatchHandlerValues } from "#template-lint/src/support/vue/component/component-options.js";
import { executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-arrow-functions-in-watch` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using arrow functions to define watcher"
    },
    fixable: null,
    schema: [],
    messages: {
      noArrowFunctionsInWatch: "You should not use an arrow function to define a watcher."
    }
  },
  create(context) {
    return executeOnVue({
      context,
      callback(componentObject) {
        const watchValue = findProperty({
          node: componentObject,
          name: "watch"
        })?.value;
        if (watchValue?.type !== "ObjectExpression") {
          return;
        }

        for (const property of watchValue.properties) {
          if (property.type !== "Property") {
            continue;
          }

          for (const handler of iterateWatchHandlerValues(property)) {
            if (handler.type === "ArrowFunctionExpression") {
              context.report({
                node: handler,
                messageId: "noArrowFunctionsInWatch"
              });
            }
          }
        }
      }
    });
  }
};
