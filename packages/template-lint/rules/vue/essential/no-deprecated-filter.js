import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-filter`: Vue 2 filters in the template */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated filters syntax (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      noDeprecatedFilter: "Filters are deprecated."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VFilterSequenceExpression(node) {
          context.report({
            node,
            loc: node.loc,
            messageId: "noDeprecatedFilter"
          });
        }
      }
    });
  }
};
