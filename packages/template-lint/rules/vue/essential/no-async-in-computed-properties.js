import { ReferenceTracker } from "@eslint-community/eslint-utils";

import {
  getScope,
  getStaticPropertyName,
  isThis,
  skipChainExpression
} from "#template-lint/src/support/vue/ast/ast.js";
import {
  getComputedProperties,
  getGetterBodyFromComputedFunction
} from "#template-lint/src/support/vue/component/component-options.js";
import { iterateReferencesTraceMap } from "#template-lint/src/support/vue/component/composition-api-references.js";
import {
  compositingVisitors,
  defineVueVisitor,
  getScriptSetupElement
} from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const PROMISE_FUNCTIONS = new Set(["then", "catch", "finally"]);
const PROMISE_METHODS = new Set(["all", "allSettled", "any", "race", "reject", "resolve", "try", "withResolvers"]);
const TIMED_FUNCTIONS = new Set(["setTimeout", "setInterval", "setImmediate", "requestAnimationFrame"]);
const EXPRESSION_TYPES = Object.freeze({
  promise: "asynchronous action",
  nextTick: "asynchronous action",
  await: "await operator",
  async: "async function declaration",
  new: "Promise object",
  timed: "timed function"
});

function isTimedFunction(node) {
  const callee = skipChainExpression(node.callee);
  const isTimed =
    (callee.type === "Identifier" && TIMED_FUNCTIONS.has(callee.name)) ||
    (callee.type === "MemberExpression" &&
      callee.object.type === "Identifier" &&
      callee.object.name === "window" &&
      TIMED_FUNCTIONS.has(getStaticPropertyName(callee) || ""));
  return isTimed && node.arguments.length > 0;
}

function skipWrapper(node) {
  let current = node;
  while (current?.expression) {
    current = current.expression;
  }

  return current;
}

function getRootObjectName(memberExpression) {
  let current = skipWrapper(memberExpression.object);
  while (current) {
    switch (current.type) {
      case "MemberExpression": {
        current = skipWrapper(current.object);
        break;
      }

      case "CallExpression": {
        const callee = skipWrapper(current.callee);
        if (callee.type !== "MemberExpression") {
          return callee.type === "Identifier" ? callee.name : null;
        }

        current = skipWrapper(callee.object);
        break;
      }

      case "Identifier": {
        return current.name;
      }

      default: {
        return null;
      }
    }
  }

  return null;
}

function isPromiseMethod({ name, callee }) {
  return (
    PROMISE_FUNCTIONS.has(name) ||
    (callee.object.type === "Identifier" && callee.object.name === "Promise" && PROMISE_METHODS.has(name))
  );
}

function isPromise({ node, ignoredObjectNames }) {
  const callee = skipChainExpression(node.callee);
  if (callee.type !== "MemberExpression") {
    return false;
  }

  const name = getStaticPropertyName(callee);
  if (
    !name ||
    !isPromiseMethod({
      name,
      callee
    })
  ) {
    return false;
  }

  const rootObjectName = getRootObjectName(callee);
  return !rootObjectName || !ignoredObjectNames.has(rootObjectName);
}

function isNextTick({ node, context }) {
  const callee = skipChainExpression(node.callee);
  if (callee.type !== "MemberExpression") {
    return false;
  }

  const name = getStaticPropertyName(callee);
  return (
    (isThis({
      node: callee.object,
      context
    }) &&
      name === "$nextTick") ||
    (callee.object.type === "Identifier" && callee.object.name === "Vue" && name === "nextTick")
  );
}

function isWithinLines({ node, body }) {
  return node.loc.start.line >= body.loc.start.line && node.loc.end.line <= body.loc.end.line;
}

/** eslint-plugin-vue's `vue/no-async-in-computed-properties` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow asynchronous actions in computed properties"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          ignoredObjectNames: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unexpectedInFunction: "Unexpected {{expressionName}} in computed function.",
      unexpectedInProperty: 'Unexpected {{expressionName}} in "{{propertyName}}" computed property.'
    }
  },
  create(context) {
    const ignoredObjectNames = new Set(context.options[0]?.ignoredObjectNames ?? []);
    const computedPropertiesMap = new Map();
    const computedFunctionNodes = [];
    let scopeStack = null;

    function verify({ node, targetBody, type, info }) {
      const computedProperties = (info ? computedPropertiesMap.get(info.node) : null) ?? [];
      const property = computedProperties.find(
        computed =>
          computed.value &&
          isWithinLines({
            node,
            body: computed.value
          }) &&
          targetBody === computed.value
      );
      if (property) {
        context.report({
          node,
          messageId: "unexpectedInProperty",
          data: {
            expressionName: EXPRESSION_TYPES[type],
            propertyName: property.key || "unknown"
          }
        });
        return;
      }

      const isInComputedFunction = computedFunctionNodes.some(
        computedFunction =>
          isWithinLines({
            node,
            body: computedFunction.body
          }) && targetBody === computedFunction.body
      );
      if (isInComputedFunction) {
        context.report({
          node,
          messageId: "unexpectedInFunction",
          data: {
            expressionName: EXPRESSION_TYPES[type]
          }
        });
      }
    }

    function callType(node) {
      if (
        isPromise({
          node,
          ignoredObjectNames
        })
      ) {
        return "promise";
      }

      if (isTimedFunction(node)) {
        return "timed";
      }

      return isNextTick({
        node,
        context
      })
        ? "nextTick"
        : null;
    }

    const nodeVisitor = {
      ":function"(node, info) {
        if (node.async) {
          verify({
            node,
            targetBody: node.body,
            type: "async",
            info
          });
        }

        scopeStack = {
          upper: scopeStack,
          body: node.body
        };
      },
      ":function:exit"() {
        scopeStack &&= scopeStack.upper;
      },
      NewExpression(node, info) {
        const isNewPromise = node.callee.type === "Identifier" && node.callee.name === "Promise";
        if (scopeStack && isNewPromise) {
          verify({
            node,
            targetBody: scopeStack.body,
            type: "new",
            info
          });
        }
      },
      CallExpression(node, info) {
        const type = scopeStack ? callType(node) : null;
        if (type) {
          verify({
            node,
            targetBody: scopeStack.body,
            type,
            info
          });
        }
      },
      AwaitExpression(node, info) {
        if (scopeStack) {
          verify({
            node,
            targetBody: scopeStack.body,
            type: "await",
            info
          });
        }
      }
    };
    const sectionVisitor = getScriptSetupElement(context)
      ? defineScriptSetupVisitor({
          context,
          visitor: nodeVisitor
        })
      : defineVueVisitor({
          context,
          visitor: {
            onVueObjectEnter(node) {
              computedPropertiesMap.set(node, getComputedProperties(node));
            },
            ...nodeVisitor
          }
        });
    return compositingVisitors(
      {
        Program(program) {
          const tracker = new ReferenceTracker(
            getScope({
              context,
              currentNode: program
            })
          );
          const computedReferences = iterateReferencesTraceMap({
            tracker,
            map: {
              computed: {
                [ReferenceTracker.CALL]: true
              }
            }
          });
          for (const { node } of computedReferences) {
            const getter = node.type === "CallExpression" ? getGetterBodyFromComputedFunction(node) : null;
            if (getter) {
              computedFunctionNodes.push(getter);
            }
          }
        }
      },
      sectionVisitor
    );
  }
};
