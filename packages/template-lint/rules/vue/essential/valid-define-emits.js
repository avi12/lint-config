import { createDefineMacroRule } from "#template-lint/src/support/vue/script-setup/define-macro-rule.js";

/** eslint-plugin-vue's `vue/valid-define-emits` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `defineEmits` compiler macro",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-define-emits.html"
    },
    fixable: null,
    schema: [],
    messages: {
      hasTypeAndArg: "`defineEmits` has both a type-only emit and an argument.",
      referencingLocally: "`defineEmits` is referencing locally declared variables.",
      multiple: "`defineEmits` has been called multiple times.",
      notDefined: "Custom events are not defined.",
      definedInBoth: "Custom events are defined in both `defineEmits` and `export default {}`."
    }
  },
  create: createDefineMacroRule({
    macroName: "defineEmits",
    optionName: "emits"
  })
};
