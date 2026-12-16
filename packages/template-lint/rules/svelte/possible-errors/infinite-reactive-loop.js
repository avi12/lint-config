import { ReferenceTracker } from "@eslint-community/eslint-utils";
import { traverseNodes } from "svelte-eslint-parser";

import { findVariable } from "#template-lint/src/support/svelte/ast-utils.js";
import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  { svelteVersions: ["3/4"] },
  {
    svelteVersions: ["5"],
    runes: [false, "undetermined"]
  }
];
const PROMISE_CALLBACK_METHODS = new Set(["then", "catch"]);
const FUNCTION_INITS = new Set(["FunctionExpression", "ArrowFunctionExpression"]);

function referencesOf(iterator) {
  return [...iterator].map(({ node, path }) => ({
    node,
    name: path.at(-1)
  }));
}

function extractTickReferences(context) {
  const referenceTracker = new ReferenceTracker(context.sourceCode.scopeManager.globalScope);
  return referencesOf(
    referenceTracker.iterateEsmReferences({
      svelte: {
        [ReferenceTracker.ESM]: true,
        tick: {
          [ReferenceTracker.CALL]: true
        }
      }
    })
  );
}

function extractTaskReferences(context) {
  const referenceTracker = new ReferenceTracker(context.sourceCode.scopeManager.globalScope);
  return referencesOf(
    referenceTracker.iterateGlobalReferences({
      setTimeout: {
        [ReferenceTracker.CALL]: true
      },
      setInterval: {
        [ReferenceTracker.CALL]: true
      },
      queueMicrotask: {
        [ReferenceTracker.CALL]: true
      }
    })
  );
}

function isChildNode({ ancestor, node }) {
  for (let { parent } = node; parent; { parent } = parent) {
    if (parent === ancestor) {
      return true;
    }
  }

  return false;
}

function isFunctionCall(node) {
  if (node.type !== "Identifier") {
    return false;
  }

  const { parent } = node;
  return parent?.type === "CallExpression" && parent.callee.type === "Identifier" && parent.callee.name === node.name;
}

function isNodeForAssign(node) {
  const { parent } = node;
  if (parent?.type === "AssignmentExpression") {
    return parent.left.type === "Identifier" && parent.left.name === node.name;
  }

  return (
    parent?.type === "MemberExpression" &&
    parent.parent?.type === "AssignmentExpression" &&
    parent.parent.left.type === "MemberExpression" &&
    parent.parent.left.object.type === "Identifier" &&
    parent.parent.left.object.name === node.name
  );
}

function getDeclarationBody(node) {
  if (node.type === "VariableDeclarator" && node.id.type === "Identifier") {
    return FUNCTION_INITS.has(node.init?.type) ? node.init.body : null;
  }

  if (node.type === "FunctionDeclaration" && node.id?.type === "Identifier") {
    return node.body;
  }

  return node.type === "ArrowFunctionExpression" ? node.body : null;
}

function isPromiseThenOrCatchBody(node) {
  if (!getDeclarationBody(node)) {
    return false;
  }

  const { parent } = node;
  if (parent?.type !== "CallExpression" || parent.callee?.type !== "MemberExpression") {
    return false;
  }

  const { property } = parent.callee;
  return property?.type === "Identifier" && PROMISE_CALLBACK_METHODS.has(property.name);
}

function getReactiveVariableReferences(context) {
  const { scopeManager } = context.sourceCode;
  const toplevelScope =
    scopeManager.globalScope?.childScopes.find(scope => scope.type === "module") || scopeManager.globalScope;
  if (!toplevelScope) {
    return [];
  }

  const reactiveVariableNodes = [];
  for (const variable of toplevelScope.variables) {
    for (const reference of variable.references) {
      if (reference.identifier.type === "Identifier" && !isFunctionCall(reference.identifier)) {
        reactiveVariableNodes.push(reference.identifier);
      }
    }
  }

  return reactiveVariableNodes;
}

function getTrackedVariableNodes({ reactiveVariableReferences, ast }) {
  const trackedNodes = new Set();
  for (const identifier of reactiveVariableReferences) {
    const isInside = ast.range[0] <= identifier.range[0] && identifier.range[1] <= ast.range[1];
    if (isInside) {
      trackedNodes.add(identifier);
    }
  }

  return trackedNodes;
}

function getFunctionDeclarationNode({ context, functionCall }) {
  const variable = findVariable({
    context,
    node: functionCall
  });
  if (!variable) {
    return null;
  }

  for (const definition of variable.defs) {
    if (definition.type === "FunctionName" && definition.node.type === "FunctionDeclaration") {
      return definition.node.body;
    }

    if (definition.type === "Variable" && FUNCTION_INITS.has(definition.node.init?.type)) {
      return definition.node.init.body;
    }
  }

  return null;
}

function isInsideOfAsyncFunction(node) {
  for (let { parent } = node; parent; { parent } = parent) {
    if (parent.type === "FunctionDeclaration" && parent.async) {
      return true;
    }

    const isAsyncFunctionDeclarator =
      parent.type === "VariableDeclarator" && FUNCTION_INITS.has(parent.init?.type) && parent.init.async;
    if (isAsyncFunctionDeclarator) {
      return true;
    }
  }

  return false;
}

function doLint({
  context,
  ast,
  tickCallExpressions,
  taskReferences,
  reactiveVariableNames,
  reactiveVariableReferences
}) {
  const processed = new Set();
  const differentTaskCalls = [...tickCallExpressions, ...taskReferences];

  function reportAssignment({ node, callFuncIdentifiers }) {
    context.report({
      node,
      loc: node.loc,
      messageId: "unexpected"
    });
    for (const callFuncIdentifier of callFuncIdentifiers) {
      context.report({
        node: callFuncIdentifier,
        loc: callFuncIdentifier.loc,
        messageId: "unexpectedCall",
        data: {
          variableName: node.name
        }
      });
    }
  }

  function verifyInternal({ body, callFuncIdentifiers, isParentSameTask }) {
    if (processed.has(body)) {
      return;
    }

    processed.add(body);
    let isSameMicroTask = isParentSameTask;
    const differentMicroTaskEnterNodes = [];
    traverseNodes(body, {
      enterNode(node) {
        if (isPromiseThenOrCatchBody(node)) {
          differentMicroTaskEnterNodes.push(node);
          isSameMicroTask = false;
        }

        for (const { node: callExpression } of differentTaskCalls) {
          if (
            isChildNode({
              ancestor: callExpression,
              node
            })
          ) {
            differentMicroTaskEnterNodes.push(node);
            isSameMicroTask = false;
          }
        }

        const isAwaitedAssignmentTarget =
          node.parent?.type === "AssignmentExpression" &&
          node.parent.right.type === "AwaitExpression" &&
          node.parent.left === node;
        if (isAwaitedAssignmentTarget) {
          differentMicroTaskEnterNodes.push(node);
          isSameMicroTask = false;
        }

        if (node.type === "Identifier" && isFunctionCall(node)) {
          const functionBody = getFunctionDeclarationNode({
            context,
            functionCall: node
          });
          if (functionBody) {
            verifyInternal({
              body: functionBody,
              callFuncIdentifiers: [...callFuncIdentifiers, node],
              isParentSameTask: isSameMicroTask
            });
          }
        }

        const isLoopingAssignment =
          !isSameMicroTask &&
          node.type === "Identifier" &&
          reactiveVariableReferences.includes(node) &&
          reactiveVariableNames.includes(node.name) &&
          isNodeForAssign(node);
        if (isLoopingAssignment) {
          reportAssignment({
            node,
            callFuncIdentifiers
          });
        }
      },
      leaveNode(node) {
        if (node.type === "AwaitExpression") {
          const isReactiveStatementBody = body.parent?.type === "SvelteReactiveStatement";
          const isLeavingTask = !isReactiveStatementBody || !isInsideOfAsyncFunction(node);
          if (isLeavingTask) {
            isSameMicroTask = false;
          }
        }

        if (differentMicroTaskEnterNodes.includes(node)) {
          isSameMicroTask = true;
        }
      }
    });
  }

  verifyInternal({
    body: ast,
    callFuncIdentifiers: [],
    isParentSameTask: true
  });
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      unexpected: "Possibly it may occur an infinite reactive loop.",
      unexpectedCall:
        "Possibly it may occur an infinite reactive loop because this function may update `{{variableName}}`."
    },
    type: "suggestion"
  },
  create(context) {
    if (
      !shouldRun({
        context,
        conditions: CONDITIONS
      })
    ) {
      return {};
    }

    return {
      SvelteReactiveStatement(node) {
        const reactiveVariableReferences = getReactiveVariableReferences(context);
        const trackedVariableNodes = getTrackedVariableNodes({
          reactiveVariableReferences,
          ast: node
        });
        doLint({
          context,
          ast: node.body,
          tickCallExpressions: extractTickReferences(context),
          taskReferences: extractTaskReferences(context),
          reactiveVariableNames: [...trackedVariableNodes].map(identifier => identifier.name),
          reactiveVariableReferences
        });
      }
    };
  }
};
