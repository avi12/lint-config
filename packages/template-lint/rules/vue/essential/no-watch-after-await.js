import { ReferenceTracker } from "@eslint-community/eslint-utils";

import { getScope, isInRange } from "#template-lint/src/support/vue/ast/ast.js";
import { iterateReferencesTraceMap } from "#template-lint/src/support/vue/component/composition-api-references.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const STOP_HANDLE_PARENT_TYPES = new Set([
  "VariableDeclarator",
  "AssignmentExpression",
  "CallExpression",
  "Property",
  "ArrayExpression"
]);

function isMaybeUsedStopHandle(node) {
  const { parent } = node;
  if (!parent) {
    return false;
  }

  if (STOP_HANDLE_PARENT_TYPES.has(parent.type)) {
    return true;
  }

  return parent.type === "ChainExpression" && isMaybeUsedStopHandle(parent);
}

/** eslint-plugin-vue's `vue/no-watch-after-await` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow asynchronously registered `watch`"
    },
    fixable: null,
    schema: [],
    messages: {
      forbidden: "`watch` is forbidden after an `await` expression."
    }
  },
  create(context) {
    const watchCallNodes = new Set();
    const setupScopes = new Map();
    let scopeStack = null;

    function currentSetupScope(node) {
      const setupScope = scopeStack ? setupScopes.get(scopeStack.scopeNode) : null;
      return setupScope &&
        isInRange({
          rangeOrNode: setupScope.range,
          target: node
        })
        ? setupScope
        : null;
    }

    return compositingVisitors(
      {
        Program(program) {
          const tracker = new ReferenceTracker(
            getScope({
              context,
              currentNode: program
            })
          );
          const watchReferences = iterateReferencesTraceMap({
            tracker,
            map: {
              watch: {
                [ReferenceTracker.CALL]: true
              },
              watchEffect: {
                [ReferenceTracker.CALL]: true
              }
            }
          });
          for (const { node } of watchReferences) {
            watchCallNodes.add(node);
          }
        }
      },
      defineVueVisitor({
        context,
        visitor: {
          onSetupFunctionEnter(node) {
            setupScopes.set(node, {
              afterAwait: false,
              range: node.range
            });
          },
          ":function"(node) {
            scopeStack = {
              upper: scopeStack,
              scopeNode: node
            };
          },
          ":function:exit"() {
            scopeStack &&= scopeStack.upper;
          },
          AwaitExpression(node) {
            const setupScope = currentSetupScope(node);
            if (setupScope) {
              setupScope.afterAwait = true;
            }
          },
          CallExpression(node) {
            const isForbidden =
              currentSetupScope(node)?.afterAwait && watchCallNodes.has(node) && !isMaybeUsedStopHandle(node);
            if (isForbidden) {
              context.report({
                node,
                messageId: "forbidden"
              });
            }
          },
          onSetupFunctionExit(node) {
            setupScopes.delete(node);
          }
        }
      })
    );
  }
};
