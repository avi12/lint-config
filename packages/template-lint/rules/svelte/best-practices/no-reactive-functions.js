import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  { svelteVersions: ["3/4"] },
  {
    svelteVersions: ["5"],
    runes: [false, "undetermined"]
  }
];
const LEADING_TOKEN_COUNT = 3;

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    hasSuggestions: true,
    schema: [],
    messages: {
      noReactiveFns: "Do not create functions inside reactive statements unless absolutely necessary.",
      fixReactiveFns: "Move the function out of the reactive statement"
    },
    type: "suggestion"
  },
  create(context) {
    if (
      !shouldRun({
        context,
        conditions: CONDITIONS
      })
    ) {
      return {};
    }

    const { sourceCode } = context;
    return {
      "SvelteReactiveStatement > ExpressionStatement > AssignmentExpression > :function"(node) {
        const statement = node.parent?.parent?.parent;
        if (!statement) {
          return;
        }

        context.report({
          node: statement,
          loc: statement.loc,
          messageId: "noReactiveFns",
          suggest: [
            {
              messageId: "fixReactiveFns",
              fix(fixer) {
                const tokens = sourceCode.getFirstTokens(statement, {
                  includeComments: false,
                  count: LEADING_TOKEN_COUNT
                });
                const hasNoExtraSpace = sourceCode.isSpaceBetween(tokens[1], tokens[2]);
                return fixer.replaceTextRange(
                  [tokens[0].range[0], tokens[1].range[1]],
                  hasNoExtraSpace ? "const" : "const "
                );
              }
            }
          ]
        });
      }
    };
  }
};
