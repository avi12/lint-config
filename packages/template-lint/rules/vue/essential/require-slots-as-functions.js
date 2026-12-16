import {
  findVariable,
  getStaticPropertyName,
  isThis,
  skipChainExpression
} from "#template-lint/src/support/vue/ast/ast.js";
import { defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const SLOT_USED_AS_VALUE_PARENT_TYPES = new Set([
  "MemberExpression",
  "VariableDeclarator",
  "SpreadElement",
  "ArrayExpression"
]);

/** eslint-plugin-vue's `vue/require-slots-as-functions` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce properties of `$slots` to be used as a function"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "Property in `$slots` should be used as function."
    }
  },
  create(context) {
    function verifyReferences({ node, reportNode }) {
      const variable = findVariable({
        context,
        node
      });
      if (!variable) {
        return;
      }

      for (const reference of variable.references) {
        if (reference.isRead()) {
          verify({
            node: reference.identifier,
            reportNode
          });
        }
      }
    }

    function verify({ node, reportNode }) {
      const { parent } = node;
      if (parent.type === "VariableDeclarator" && parent.id.type === "Identifier") {
        verifyReferences({
          node: parent.id,
          reportNode
        });
        return;
      }

      const isAssignedToIdentifier =
        parent.type === "AssignmentExpression" && parent.right === node && parent.left.type === "Identifier";
      if (isAssignedToIdentifier) {
        verifyReferences({
          node: parent.left,
          reportNode
        });
        return;
      }

      if (parent.type === "ChainExpression") {
        verify({
          node: parent,
          reportNode
        });
        return;
      }

      if (SLOT_USED_AS_VALUE_PARENT_TYPES.has(parent.type)) {
        context.report({
          node: reportNode,
          messageId: "unexpected"
        });
      }
    }

    return defineVueVisitor({
      context,
      visitor: {
        MemberExpression(node) {
          const object = skipChainExpression(node.object);
          const isSlotAccess =
            object.type === "MemberExpression" &&
            getStaticPropertyName(object) === "$slots" &&
            isThis({
              node: object.object,
              context
            }) &&
            node.property.type !== "PrivateIdentifier";
          if (!isSlotAccess) {
            return;
          }

          verify({
            node,
            reportNode: node.property
          });
        }
      }
    });
  }
};
