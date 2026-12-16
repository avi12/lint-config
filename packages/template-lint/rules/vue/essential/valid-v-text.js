import { createValueDirectiveRule } from "#template-lint/src/support/vue/template/directive-checks.js";

/** eslint-plugin-vue's `vue/valid-v-text` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-text` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-text.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-text' directives require no argument.",
      unexpectedModifier: "'v-text' directives require no modifier.",
      expectedValue: "'v-text' directives require that attribute value."
    }
  },
  create: createValueDirectiveRule({ name: "text" })
};
