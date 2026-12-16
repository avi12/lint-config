import { ReferenceTracker } from "@eslint-community/eslint-utils";

import { getScope, isInRange } from "#template-lint/src/support/vue/ast/ast.js";
import { iterateReferencesTraceMap } from "#template-lint/src/support/vue/component/composition-api-references.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const LIFECYCLE_HOOKS = [
  "onBeforeMount",
  "onBeforeUnmount",
  "onBeforeUpdate",
  "onErrorCaptured",
  "onMounted",
  "onRenderTracked",
  "onRenderTriggered",
  "onUnmounted",
  "onUpdated",
  "onActivated",
  "onDeactivated"
];
const MAX_HOOK_ARGUMENTS = 2;

/** eslint-plugin-vue's `vue/no-lifecycle-after-await` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow asynchronously registered lifecycle hooks"
    },
    fixable: null,
    schema: [],
    messages: {
      forbidden: "Lifecycle hooks are forbidden after an `await` expression."
    }
  },
  create(context) {
    const lifecycleHookCallNodes = new Set();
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
          const traceMap = Object.fromEntries(LIFECYCLE_HOOKS.map(hook => [hook, { [ReferenceTracker.CALL]: true }]));
          for (const { node } of iterateReferencesTraceMap({
            tracker,
            map: traceMap
          })) {
            lifecycleHookCallNodes.add(node);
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
              currentSetupScope(node)?.afterAwait &&
              lifecycleHookCallNodes.has(node) &&
              node.arguments.length < MAX_HOOK_ARGUMENTS;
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
