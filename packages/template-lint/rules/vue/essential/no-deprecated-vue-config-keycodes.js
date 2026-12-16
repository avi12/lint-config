import { skipChainExpression } from "#template-lint/src/support/vue/ast/ast.js";

/** eslint-plugin-vue's `vue/no-deprecated-vue-config-keycodes` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `Vue.config.keyCodes` (in Vue.js 3.0.0+)"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "`Vue.config.keyCodes` are deprecated."
    }
  },
  create(context) {
    return {
      "MemberExpression[property.type='Identifier'][property.name='keyCodes']"(node) {
        const config = skipChainExpression(node.object);
        const isVueConfig =
          config.type === "MemberExpression" &&
          config.property.type === "Identifier" &&
          config.property.name === "config" &&
          config.object.type === "Identifier" &&
          config.object.name === "Vue";
        if (!isVueConfig) {
          return;
        }

        context.report({
          node,
          messageId: "unexpected"
        });
      }
    };
  }
};
