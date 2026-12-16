import { isThis } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-deprecated-dollar-scopedslots-api`: `$scopedSlots`, fixed to `$slots` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `$scopedSlots` (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: "code",
    schema: [],
    messages: {
      deprecated: "The `$scopedSlots` is deprecated."
    }
  },
  create(context) {
    function report(node) {
      context.report({
        node,
        messageId: "deprecated",
        fix: fixer => fixer.replaceText(node, "$slots")
      });
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VExpressionContainer(node) {
          for (const reference of node.references) {
            if (!reference.variable && reference.id.name === "$scopedSlots") {
              report(reference.id);
            }
          }
        }
      },
      scriptVisitor: defineVueVisitor({
        context,
        visitor: {
          MemberExpression(node) {
            const isScopedSlots =
              node.property.type === "Identifier" &&
              node.property.name === "$scopedSlots" &&
              isThis({
                node: node.object,
                context
              });
            if (isScopedSlots) {
              report(node.property);
            }
          }
        }
      })
    });
  }
};
