const PHRASES = {
  ObjectExpression: "object",
  ArrayExpression: "array",
  ArrowFunctionExpression: "function",
  FunctionExpression: "function",
  ClassExpression: "class"
};

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      unexpected: "Unexpected {{phrase}} in text mustache interpolation."
    }
  },
  create(context) {
    return {
      SvelteMustacheTag(node) {
        const phrase = PHRASES[node.expression.type];
        if (!phrase) {
          return;
        }

        const isWholeAttributeValue = node.parent.type === "SvelteAttribute" && node.parent.value.length === 1;
        if (isWholeAttributeValue) {
          return;
        }

        context.report({
          node,
          messageId: "unexpected",
          data: {
            phrase
          }
        });
      }
    };
  }
};
