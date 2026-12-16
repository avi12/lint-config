import { createValueDirectiveRule } from "#template-lint/src/support/vue/template/directive-checks.js";

/** eslint-plugin-vue's `vue/valid-v-show` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-show` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-show.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-show' directives require no argument.",
      unexpectedModifier: "'v-show' directives require no modifier.",
      expectedValue: "'v-show' directives require that attribute value.",
      unexpectedTemplate: "'v-show' directives cannot be put on <template> tags."
    }
  },
  create: createValueDirectiveRule({
    name: "show",
    visit({ context, node }) {
      if (node.parent.parent.name === "template") {
        context.report({
          node,
          messageId: "unexpectedTemplate"
        });
      }
    }
  })
};
