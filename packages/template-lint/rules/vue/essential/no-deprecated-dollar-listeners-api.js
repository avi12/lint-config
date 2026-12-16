import { isThis } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-dollar-listeners-api`: `$listeners` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `$listeners` (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      deprecated: "The `$listeners` is deprecated."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VExpressionContainer(node) {
          for (const reference of node.references) {
            if (!reference.variable && reference.id.name === "$listeners") {
              context.report({
                node: reference.id,
                messageId: "deprecated"
              });
            }
          }
        }
      },
      scriptVisitor: defineVueVisitor({
        context,
        visitor: {
          MemberExpression(node) {
            const isListeners =
              node.property.type === "Identifier" &&
              node.property.name === "$listeners" &&
              isThis({
                node: node.object,
                context
              });
            if (isListeners) {
              context.report({
                node: node.property,
                messageId: "deprecated"
              });
            }
          }
        }
      })
    });
  }
};
