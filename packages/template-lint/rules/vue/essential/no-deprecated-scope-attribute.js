import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-scope-attribute` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow deprecated `scope` attribute (in Vue.js 2.5.0+)"
    },
    fixable: "code",
    schema: [],
    messages: {
      forbiddenScopeAttribute: "`scope` attributes are deprecated."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true] > VDirectiveKey[name.name='scope']"(scopeKey) {
          context.report({
            node: scopeKey,
            messageId: "forbiddenScopeAttribute",
            fix: fixer => fixer.replaceText(scopeKey, "slot-scope")
          });
        }
      }
    });
  }
};
