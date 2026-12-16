import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [{ svelteVersions: ["5"] }];

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      uselessSnippet: "Found an unnecessary children snippet."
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
      SvelteSnippetBlock(node) {
        const isUseless = node.parent.type === "SvelteElement" && node.id.name === "children" && !node.params.length;
        if (isUseless) {
          context.report({
            node,
            messageId: "uselessSnippet"
          });
        }
      }
    };
  }
};
