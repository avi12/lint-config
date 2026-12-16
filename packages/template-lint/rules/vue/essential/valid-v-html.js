import { createValueDirectiveRule } from "#template-lint/src/support/vue/template/directive-checks.js";

/** eslint-plugin-vue's `vue/valid-v-html` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-html` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-html.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-html' directives require no argument.",
      unexpectedModifier: "'v-html' directives require no modifier.",
      expectedValue: "'v-html' directives require that attribute value."
    }
  },
  create: createValueDirectiveRule({ name: "html" })
};
