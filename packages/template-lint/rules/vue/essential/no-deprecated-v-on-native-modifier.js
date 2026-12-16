import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-v-on-native-modifier` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `.native` modifiers (in Vue.js 3.0.0+)"
    },
    fixable: null,
    schema: [],
    messages: {
      deprecated: "'.native' modifier on 'v-on' directive is deprecated."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='on'] > VDirectiveKey > VIdentifier[name='native']"(node) {
          if (!node.parent.modifiers.includes(node)) {
            return;
          }

          context.report({
            node,
            messageId: "deprecated"
          });
        }
      }
    });
  }
};
