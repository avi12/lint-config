import { directiveVisitor, reportMissingValue } from "#template-lint/src/support/vue/template/directive-checks.js";

const VALID_MODIFIERS = new Set(["prop", "camel", "sync", "attr"]);

/** eslint-plugin-vue's `vue/valid-v-bind` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-bind` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-bind.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unsupportedModifier: "'v-bind' directives don't support the modifier '{{name}}'.",
      expectedValue: "'v-bind' directives require an attribute value."
    }
  },
  create(context) {
    return directiveVisitor({
      context,
      name: "bind",
      visit(node) {
        for (const modifier of node.key.modifiers) {
          if (!VALID_MODIFIERS.has(modifier.name)) {
            context.report({
              node: modifier,
              messageId: "unsupportedModifier",
              data: {
                name: modifier.name
              }
            });
          }
        }

        reportMissingValue({
          context,
          node
        });
      }
    });
  }
};
