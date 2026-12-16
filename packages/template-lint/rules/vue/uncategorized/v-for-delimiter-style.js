import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/v-for-delimiter-style`: `in` or `of` in `v-for` */
export default {
  meta: {
    type: "layout",
    docs: {
      description: "enforce `v-for` directive's delimiter style"
    },
    fixable: "code",
    schema: [{ enum: ["in", "of"] }],
    messages: {
      expected: "Expected '{{preferredDelimiter}}' instead of '{{usedDelimiter}}' in 'v-for'."
    }
  },
  create(context) {
    const preferredDelimiter = context.options[0] || "in";
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VForExpression(node) {
          const tokenStore = context.sourceCode.parserServices.getTemplateBodyTokenStore();
          const lastLeftNode = node.left.at(-1);
          const delimiterToken = tokenStore.getTokenAfter(
            lastLeftNode ?? tokenStore.getFirstToken(node),
            token => token.type !== "Punctuator"
          );
          if (delimiterToken.value === preferredDelimiter) {
            return;
          }

          context.report({
            node,
            loc: node.loc,
            messageId: "expected",
            data: {
              preferredDelimiter,
              usedDelimiter: delimiterToken.value
            },
            fix: fixer => fixer.replaceText(delimiterToken, preferredDelimiter)
          });
        }
      }
    });
  }
};
