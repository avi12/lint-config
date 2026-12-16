import { createBareDirectiveRule } from "#template-lint/src/support/vue/template/directive-checks.js";

/** eslint-plugin-vue's `vue/valid-v-cloak` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-cloak` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-cloak.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-cloak' directives require no argument.",
      unexpectedModifier: "'v-cloak' directives require no modifier.",
      unexpectedValue: "'v-cloak' directives require no attribute value."
    }
  },
  create: createBareDirectiveRule("cloak")
};
