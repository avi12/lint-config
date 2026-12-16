import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-v-bind-sync` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow use of deprecated `.sync` modifier on `v-bind` directive (in Vue.js 3.0.0+)"
    },
    fixable: "code",
    schema: [],
    messages: {
      syncModifierIsDeprecated: "'.sync' modifier on 'v-bind' directive is deprecated. Use 'v-model:propName' instead."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='bind']"(node) {
          const hasSync = node.key.modifiers.some(modifier => modifier.name === "sync");
          if (!hasSync) {
            return;
          }

          context.report({
            node,
            loc: node.loc,
            messageId: "syncModifierIsDeprecated",
            fix(fixer) {
              if (node.key.argument === null || node.key.modifiers.length > 1) {
                return null;
              }

              const bindArgument = context.sourceCode.getText(node.key.argument);
              return fixer.replaceText(node.key, `v-model:${bindArgument}`);
            }
          });
        }
      }
    });
  }
};
