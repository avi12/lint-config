import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-textarea-mustache`: a mustache as `<textarea>` content */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow mustaches in `<textarea>`",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "Unexpected mustache. Use 'v-model' instead."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VElement[rawName='textarea'] VExpressionContainer"(node) {
          if (node.parent.type !== "VElement") {
            return;
          }

          context.report({
            node,
            loc: node.loc,
            messageId: "unexpected"
          });
        }
      }
    });
  }
};
