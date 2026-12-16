import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-inline-template`: the Vue 2 `inline-template` attribute */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `inline-template` attribute (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "`inline-template` are deprecated."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=false] > VIdentifier[rawName='inline-template']"(node) {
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
