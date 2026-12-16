import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  {
    svelteVersions: ["5"],
    runes: [true, "undetermined"]
  }
];

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      unexpected: "Do not use $inspect directive"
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

    return {
      Identifier(node) {
        if (node.name !== "$inspect") {
          return;
        }

        context.report({
          messageId: "unexpected",
          node
        });
      }
    };
  }
};
