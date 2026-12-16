import { extractStoreReferences } from "#template-lint/src/support/svelte/store-references.js";

const ASYNC_KEYWORD_LENGTH = "async".length;
const FUNCTION_TYPES = new Set(["ArrowFunctionExpression", "FunctionExpression"]);

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      unexpected: "Do not pass async functions to svelte stores."
    }
  },
  create(context) {
    return {
      Program() {
        for (const { node } of extractStoreReferences({ context })) {
          const [, callback] = node.arguments;
          const isAsyncFunction = callback && FUNCTION_TYPES.has(callback.type) && callback.async;
          if (!isAsyncFunction) {
            continue;
          }

          const { start } = callback.loc;
          context.report({
            node: callback,
            loc: {
              start,
              end: {
                line: start.line,
                column: start.column + ASYNC_KEYWORD_LENGTH
              }
            },
            messageId: "unexpected"
          });
        }
      }
    };
  }
};
