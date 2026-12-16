import { createBareDirectiveRule } from "#template-lint/src/support/vue/template/directive-checks.js";

/** eslint-plugin-vue's `vue/valid-v-pre` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-pre` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-pre.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-pre' directives require no argument.",
      unexpectedModifier: "'v-pre' directives require no modifier.",
      unexpectedValue: "'v-pre' directives require no attribute value."
    }
  },
  create: createBareDirectiveRule("pre")
};
