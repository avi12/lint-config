/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    hasSuggestions: true,
    schema: [],
    messages: {
      unexpected: "Unexpected `{@debug}`.",
      suggestRemove: "Remove `{@debug}` from the source"
    },
    type: "problem"
  },
  create(context) {
    return {
      SvelteDebugTag(node) {
        context.report({
          node,
          messageId: "unexpected",
          suggest: [
            {
              messageId: "suggestRemove",
              fix: fixer => fixer.remove(node)
            }
          ]
        });
      }
    };
  }
};
