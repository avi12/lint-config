import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  { svelteVersions: ["3/4"] },
  {
    svelteVersions: ["5"],
    runes: [false, "undetermined"]
  }
];
const LITERAL_ASSIGNMENT = [
  '[right.type="Literal"]',
  '[right.type="ArrayExpression"][right.elements.length=0]',
  '[right.type="ObjectExpression"][right.properties.length=0]'
].join(",");

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    hasSuggestions: true,
    schema: [],
    messages: {
      noReactiveLiterals: "Do not assign literal values inside reactive statements unless absolutely necessary.",
      fixReactiveLiteral: "Move the literal out of the reactive statement into an assignment"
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
      [`SvelteReactiveStatement > ExpressionStatement > AssignmentExpression:matches(${LITERAL_ASSIGNMENT})`](node) {
        const statement = node.parent?.parent;
        if (!statement) {
          return;
        }

        context.report({
          node: statement,
          loc: statement.loc,
          messageId: "noReactiveLiterals",
          suggest: [
            {
              messageId: "fixReactiveLiteral",
              fix: fixer => [
                fixer.insertTextBefore(statement, `let ${sourceCode.getText(node)}`),
                fixer.remove(statement)
              ]
            }
          ]
        });
      }
    };
  }
};
