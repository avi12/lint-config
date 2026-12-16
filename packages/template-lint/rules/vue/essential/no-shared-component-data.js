import { findProperty } from "#template-lint/src/support/vue/ast/ast.js";
import { executeOnVueComponent } from "#template-lint/src/support/vue/component/component-executors.js";

const VALID_PROPERTY_TYPES = new Set(["FunctionExpression", "ArrowFunctionExpression", "Identifier"]);

function isPunctuator({ token, value }) {
  return token?.type === "Punctuator" && token.value === value;
}

function getFirstAndLastTokens({ node, sourceCode }) {
  let first = sourceCode.getFirstToken(node);
  let last = sourceCode.getLastToken(node);
  for (;;) {
    const previous = sourceCode.getTokenBefore(first);
    const next = sourceCode.getTokenAfter(last);
    const isParenthesized =
      isPunctuator({
        token: previous,
        value: "("
      }) &&
      isPunctuator({
        token: next,
        value: ")"
      });
    if (!isParenthesized) {
      return {
        first,
        last
      };
    }

    first = previous;
    last = next;
  }
}

/** eslint-plugin-vue's `vue/no-shared-component-data`: a component `data` that is not a function */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce component's data property to be a function",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: "code",
    schema: [],
    messages: {
      dataPropertyMustBeFunction: "`data` property in component must be a function."
    }
  },
  create(context) {
    const { sourceCode } = context;
    return executeOnVueComponent({
      context,
      callback(objectExpression) {
        const invalidData = findProperty({
          node: objectExpression,
          name: "data",
          isMatching: property => !VALID_PROPERTY_TYPES.has(property.value.type)
        });
        if (!invalidData) {
          return;
        }

        context.report({
          node: invalidData,
          messageId: "dataPropertyMustBeFunction",
          fix(fixer) {
            const { first, last } = getFirstAndLastTokens({
              node: invalidData.value,
              sourceCode
            });
            return [fixer.insertTextBefore(first, "function() {\nreturn "), fixer.insertTextAfter(last, ";\n}")];
          }
        });
      }
    });
  }
};
