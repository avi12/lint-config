import { createDefineMacroRule } from "#template-lint/src/support/vue/script-setup/define-macro-rule.js";

/** eslint-plugin-vue's `vue/valid-define-props` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `defineProps` compiler macro",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-define-props.html"
    },
    fixable: null,
    schema: [],
    messages: {
      hasTypeAndArg: "`defineProps` has both a type-only props and an argument.",
      referencingLocally: "`defineProps` is referencing locally declared variables.",
      multiple: "`defineProps` has been called multiple times.",
      notDefined: "Props are not defined.",
      definedInBoth: "Props are defined in both `defineProps` and `export default {}`."
    }
  },
  create: createDefineMacroRule({
    macroName: "defineProps",
    optionName: "props"
  })
};
