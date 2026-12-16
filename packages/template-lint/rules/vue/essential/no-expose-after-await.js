import {
  findVariable,
  getStaticPropertyName,
  isInRange,
  skipChainExpression
} from "#template-lint/src/support/vue/ast/ast.js";
import { findAssignmentProperty } from "#template-lint/src/support/vue/component/component-options.js";
import {
  compositingVisitors,
  defineVueVisitor,
  getScriptSetupElement
} from "#template-lint/src/support/vue/component/visitors.js";

function getCalleeMemberNode(node) {
  const callee = skipChainExpression(node.callee);
  if (callee.type !== "MemberExpression") {
    return null;
  }

  const name = getStaticPropertyName(callee);
  return name
    ? {
        name,
        member: callee
      }
    : null;
}

function readReferenceIds(variable) {
  const ids = new Set();
  for (const reference of variable.references) {
    if (reference.isRead()) {
      ids.add(reference.identifier);
    }
  }

  return ids;
}

function setupScopeOf({ context, node }) {
  const contextParam = node.params[1];
  const isUnsupported = !contextParam || contextParam.type === "RestElement" || contextParam.type === "ArrayPattern";
  if (isUnsupported) {
    return null;
  }

  let contextReferenceIds = new Set();
  let exposeReferenceIds = new Set();
  if (contextParam.type === "ObjectPattern") {
    const exposeProperty = findAssignmentProperty({
      pattern: contextParam,
      name: "expose"
    });
    if (!exposeProperty) {
      return null;
    }

    const exposeParam = exposeProperty.value;
    const variable =
      exposeParam.type === "Identifier"
        ? findVariable({
            context,
            node: exposeParam
          })
        : null;
    if (!variable) {
      return null;
    }

    exposeReferenceIds = readReferenceIds(variable);
  } else if (contextParam.type === "Identifier") {
    const variable = findVariable({
      context,
      node: contextParam
    });
    if (!variable) {
      return null;
    }

    contextReferenceIds = readReferenceIds(variable);
  }

  return {
    afterAwait: false,
    range: node.range,
    isExposeReferenceId: id => exposeReferenceIds.has(id),
    isContextReferenceId: id => contextReferenceIds.has(id)
  };
}

/** eslint-plugin-vue's `vue/no-expose-after-await` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow asynchronously registered `expose`"
    },
    fixable: null,
    schema: [],
    messages: {
      forbidden: "`{{name}}` is forbidden after an `await` expression."
    }
  },
  create(context) {
    const setupScopes = new Map();
    let scopeStack = null;
    const scriptSetup = getScriptSetupElement(context);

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

    function reportExposeCall(node) {
      const setupScope = currentSetupScope(node);
      if (!setupScope?.afterAwait) {
        return;
      }

      const { isContextReferenceId, isExposeReferenceId } = setupScope;
      if (node.callee.type === "Identifier" && isExposeReferenceId(node.callee, node)) {
        context.report({
          node,
          messageId: "forbidden",
          data: {
            name: node.callee.name
          }
        });
        return;
      }

      const expose = getCalleeMemberNode(node);
      const isContextExpose =
        expose?.name === "expose" &&
        expose.member.object.type === "Identifier" &&
        isContextReferenceId(expose.member.object);
      if (isContextExpose) {
        context.report({
          node,
          messageId: "forbidden",
          data: {
            name: expose.name
          }
        });
      }
    }

    const scriptSetupVisitor = scriptSetup
      ? {
          Program(node) {
            setupScopes.set(node, {
              afterAwait: false,
              range: scriptSetup.range,
              isExposeReferenceId: (id, callNode) =>
                callNode.parent.type === "ExpressionStatement" &&
                callNode.parent.parent === node &&
                id.name === "defineExpose",
              isContextReferenceId: () => false
            });
          }
        }
      : {};
    return compositingVisitors(
      {
        Program(node) {
          scopeStack = {
            upper: scopeStack,
            scopeNode: node
          };
        }
      },
      {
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
        CallExpression: reportExposeCall
      },
      scriptSetupVisitor,
      defineVueVisitor({
        context,
        visitor: {
          onSetupFunctionEnter(node) {
            const setupScope = setupScopeOf({
              context,
              node
            });
            if (setupScope) {
              setupScopes.set(node, setupScope);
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
