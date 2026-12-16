import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/require-component-is`: `<component>` without `v-bind:is` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "require `v-bind:is` of `<component>` elements",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      requireComponentIs: "Expected '<component>' elements to have 'v-bind:is' attribute."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VElement[name='component']"(node) {
          if (
            !hasDirective({
              node,
              name: "bind",
              argument: "is"
            })
          ) {
            context.report({
              node,
              loc: node.loc,
              messageId: "requireComponentIs"
            });
          }
        }
      }
    });
  }
};
