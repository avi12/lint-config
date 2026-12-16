import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-v-is` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow deprecated `v-is` directive (in Vue.js 3.1.0+)"
    },
    fixable: null,
    schema: [],
    messages: {
      forbiddenVIs: "`v-is` directive is deprecated."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='is']"(node) {
          context.report({
            node: node.key,
            messageId: "forbiddenVIs"
          });
        }
      }
    });
  }
};
