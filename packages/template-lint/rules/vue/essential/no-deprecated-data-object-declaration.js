import { isClosingParenToken, isOpeningParenToken } from "#template-lint/src/support/eslint-utils/token-predicates.js";
import { findProperty } from "#template-lint/src/support/vue/ast/ast.js";
import { executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";

const VALID_DATA_TYPES = new Set(["FunctionExpression", "ArrowFunctionExpression", "Identifier"]);

function getFirstAndLastTokens({ node, sourceCode }) {
  let first = sourceCode.getFirstToken(node);
  let last = sourceCode.getLastToken(node);
  for (;;) {
    const previous = sourceCode.getTokenBefore(first);
    const next = sourceCode.getTokenAfter(last);
    const isParenthesized = isOpeningParenToken(previous) && isClosingParenToken(next);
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

/** eslint-plugin-vue's `vue/no-deprecated-data-object-declaration`: `data` as an object, fixed to a function */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated object declaration on data (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: "code",
    schema: [],
    messages: {
      objectDeclarationIsDeprecated:
        "Object declaration on 'data' property is deprecated. Using function declaration instead."
    }
  },
  create(context) {
    const { sourceCode } = context;
    return executeOnVue({
      context,
      callback(object) {
        const invalidData = findProperty({
          node: object,
          name: "data",
          isMatching: property => !VALID_DATA_TYPES.has(property.value.type)
        });
        if (!invalidData) {
          return;
        }

        context.report({
          node: invalidData,
          messageId: "objectDeclarationIsDeprecated",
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
