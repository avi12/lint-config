import { createBareDirectiveRule } from "#template-lint/src/support/vue/template/directive-checks.js";

/** eslint-plugin-vue's `vue/valid-v-once` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-once` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-once.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-once' directives require no argument.",
      unexpectedModifier: "'v-once' directives require no modifier.",
      unexpectedValue: "'v-once' directives require no attribute value."
    }
  },
  create: createBareDirectiveRule("once")
};
