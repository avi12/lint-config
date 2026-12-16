import {
  findVariable,
  getStaticPropertyName,
  isThis,
  skipChainExpression
} from "#template-lint/src/support/vue/ast/ast.js";
import { defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const SLOT_OBJECTS = new Set(["$slots", "$scopedSlots"]);

/** eslint-plugin-vue's `vue/no-multiple-slot-args` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow passing multiple arguments to scoped slots",
      categories: ["vue3-recommended", "vue2-recommended"],
      url: "https://eslint.vuejs.org/rules/no-multiple-slot-args.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "Unexpected multiple arguments.",
      unexpectedSpread: "Unexpected spread argument."
    }
  },
  create(context) {
    function verifyReferences(node) {
      const variable = findVariable({
        context,
        node
      });
      if (!variable) {
        return;
      }

      for (const reference of variable.references) {
        if (reference.isRead()) {
          verify(reference.identifier);
        }
      }
    }

    function verify(node) {
      const { parent } = node;
      if (parent.type === "VariableDeclarator" && parent.id.type === "Identifier") {
        verifyReferences(parent.id);
        return;
      }

      const isAssigned =
        parent.type === "AssignmentExpression" && parent.right === node && parent.left.type === "Identifier";
      if (isAssigned) {
        verifyReferences(parent.left);
        return;
      }

      const isSlotCall =
        parent.type === "CallExpression" && !parent.arguments.includes(node) && parent.arguments.length > 0;
      if (!isSlotCall) {
        return;
      }

      if (parent.arguments.length > 1) {
        context.report({
          node: parent.arguments[1],
          messageId: "unexpected"
        });
      }

      if (parent.arguments[0].type === "SpreadElement") {
        context.report({
          node: parent.arguments[0],
          messageId: "unexpectedSpread"
        });
      }
    }

    return defineVueVisitor({
      context,
      visitor: {
        MemberExpression(node) {
          const object = skipChainExpression(node.object);
          if (object.type !== "MemberExpression") {
            return;
          }

          const name = getStaticPropertyName(object);
          const isSlotObject =
            Boolean(name) &&
            SLOT_OBJECTS.has(name) &&
            isThis({
              node: object.object,
              context
            });
          if (isSlotObject) {
            verify(node);
          }
        }
      }
    });
  }
};
