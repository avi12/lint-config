/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      expectedKey: "Each block should have a key"
    },
    type: "suggestion"
  },
  create(context) {
    return {
      SvelteEachBlock(node) {
        const isUnkeyed = node.context != null && node.key == null;
        if (!isUnkeyed) {
          return;
        }

        const closingBrace = context.sourceCode.getTokenAfter(node.index ?? node.context);
        context.report({
          node,
          loc: {
            start: node.loc.start,
            end: closingBrace.loc.end
          },
          messageId: "expectedKey"
        });
      }
    };
  }
};
