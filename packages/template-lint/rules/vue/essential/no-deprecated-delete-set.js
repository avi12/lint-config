import { ReferenceTracker } from "@eslint-community/eslint-utils";

import { getScope, isThis } from "#template-lint/src/support/vue/ast/ast.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const DELETED_IMPORT_APIS = {
  set: {
    [ReferenceTracker.CALL]: true
  },
  del: {
    [ReferenceTracker.CALL]: true
  }
};
const DEPRECATED_APIS = new Set(["set", "delete"]);
const DEPRECATED_DOLLAR_APIS = new Set(["$set", "$delete"]);

function isVue(node) {
  return node.type === "Identifier" && node.name === "Vue";
}

function isDeprecatedCall({ identifier, context }) {
  const member = identifier.parent;
  const isCalledMember =
    member.type === "MemberExpression" && member.parent.type === "CallExpression" && member.parent.callee === member;
  if (!isCalledMember) {
    return false;
  }

  return (
    (DEPRECATED_DOLLAR_APIS.has(identifier.name) &&
      isThis({
        node: member.object,
        context
      })) ||
    (DEPRECATED_APIS.has(identifier.name) && isVue(member.object))
  );
}

/** eslint-plugin-vue's `vue/no-deprecated-delete-set`: `$set`, `$delete`, `Vue.set` and the `set`/`del` imports */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `$delete` and `$set` (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      deprecated: "The `$delete`, `$set` is deprecated."
    }
  },
  create(context) {
    const nodeVisitor = {
      Identifier(node) {
        if (
          isDeprecatedCall({
            identifier: node,
            context
          })
        ) {
          context.report({
            node,
            messageId: "deprecated"
          });
        }
      }
    };
    return compositingVisitors(
      defineVueVisitor({
        context,
        visitor: nodeVisitor
      }),
      defineScriptSetupVisitor({
        context,
        visitor: nodeVisitor
      }),
      {
        Program(node) {
          const tracker = new ReferenceTracker(
            getScope({
              context,
              currentNode: node
            })
          );
          const esmTraceMap = {
            vue: {
              [ReferenceTracker.ESM]: true,
              ...DELETED_IMPORT_APIS
            }
          };
          const cjsTraceMap = {
            vue: {
              ...DELETED_IMPORT_APIS
            }
          };
          const references = [
            ...tracker.iterateEsmReferences(esmTraceMap),
            ...tracker.iterateCjsReferences(cjsTraceMap)
          ];
          for (const reference of references) {
            context.report({
              node: reference.node.callee,
              messageId: "deprecated"
            });
          }
        }
      }
    );
  }
};
