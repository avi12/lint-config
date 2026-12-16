const Location = Object.freeze({
  BELOW: "below",
  BESIDE: "beside"
});

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "layout",
    fixable: "whitespace",
    schema: [
      {
        type: "object",
        properties: {
          multiline: {
            enum: [Location.BELOW, Location.BESIDE]
          },
          singleline: {
            enum: [Location.BELOW, Location.BESIDE]
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      expected: "Expected a linebreak before this attribute.",
      unexpected: "Expected no linebreak before this attribute."
    }
  },
  create(context) {
    const multiline = context.options[0]?.multiline || Location.BELOW;
    const singleline = context.options[0]?.singleline || Location.BESIDE;
    const { sourceCode } = context;

    function report({ firstAttribute, location }) {
      const isBeside = location === Location.BESIDE;
      context.report({
        node: firstAttribute,
        messageId: isBeside ? "unexpected" : "expected",
        fix(fixer) {
          const previousToken = sourceCode.getTokenBefore(firstAttribute, { includeComments: true });
          return fixer.replaceTextRange([previousToken.range[1], firstAttribute.range[0]], isBeside ? " " : "\n");
        }
      });
    }

    return {
      SvelteStartTag(node) {
        const [firstAttribute] = node.attributes;
        if (!firstAttribute) {
          return;
        }

        const lastAttribute = node.attributes.at(-1);
        const isSingleLine = firstAttribute.loc.start.line === lastAttribute.loc.end.line;
        const location = isSingleLine ? singleline : multiline;
        const nameEndLine = node.parent.name.loc.end.line;
        const startLine = firstAttribute.loc.start.line;
        const isPlaced = location === Location.BESIDE ? nameEndLine === startLine : nameEndLine < startLine;
        if (isPlaced) {
          return;
        }

        report({
          firstAttribute,
          location
        });
      }
    };
  }
};
