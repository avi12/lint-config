import { getPropertyName } from "@eslint-community/eslint-utils";

import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const MUTATING_ARRAY_METHOD = /^(?:push|pop|shift|unshift|reverse|splice|sort|copyWithin|fill)$/u;
const CONDITIONS = [
  { svelteVersions: ["3/4"] },
  {
    svelteVersions: ["5"],
    runes: [false, "undetermined"]
  }
];

function whenLeftSide({ node, parent }) {
  return parent.left === node
    ? {
        type: "reassign",
        node: parent
      }
    : null;
}

const CHECK_REASSIGN = {
  UpdateExpression: ({ parent }) => ({
    type: "reassign",
    node: parent
  }),
  UnaryExpression: ({ parent }) =>
    parent.operator === "delete"
      ? {
          type: "reassign",
          node: parent
        }
      : null,
  AssignmentExpression: whenLeftSide,
  ForInStatement: whenLeftSide,
  ForOfStatement: whenLeftSide,
  CallExpression({ node, parent, pathNodes }) {
    const isMethodCall = pathNodes.length > 0 && parent.callee === node;
    if (!isMethodCall) {
      return null;
    }

    const callName = getPropertyName(pathNodes.at(-1));
    if (!callName || !MUTATING_ARRAY_METHOD.test(callName)) {
      return null;
    }

    return {
      type: "reassign",
      node: parent,
      pathNodes: pathNodes.slice(0, -1)
    };
  },
  MemberExpression: ({ node, parent, pathNodes }) =>
    parent.object === node
      ? {
          type: "check",
          node: parent,
          pathNodes: [...pathNodes, parent]
        }
      : null,
  ChainExpression: ({ parent }) => ({
    type: "check",
    node: parent
  }),
  ConditionalExpression: ({ node, parent }) =>
    parent.test === node
      ? null
      : {
          type: "check",
          node: parent
        },
  Property({ node, parent }) {
    const isPatternValue = parent.value === node && parent.parent?.type === "ObjectPattern";
    return isPatternValue
      ? {
          type: "check",
          node: parent.parent
        }
      : null;
  },
  ArrayPattern: ({ node, parent }) =>
    parent.elements.includes(node)
      ? {
          type: "check",
          node: parent
        }
      : null,
  RestElement({ node, parent }) {
    const isRestTarget = parent.argument === node && Boolean(parent.parent);
    return isRestTarget
      ? {
          type: "check",
          node: parent.parent
        }
      : null;
  },
  SvelteDirective({ node, parent }) {
    if (parent.kind !== "Binding") {
      return null;
    }

    return parent.shorthand || parent.expression === node
      ? {
          type: "reassign",
          node: parent
        }
      : null;
  }
};

function getReassignData(expression) {
  let pathNodes = [];
  for (let node = expression; node.parent;) {
    const { parent } = node;
    const result = CHECK_REASSIGN[parent.type]?.({
      node,
      parent,
      pathNodes
    });
    if (!result) {
      return null;
    }

    pathNodes = result.pathNodes || pathNodes;

    if (result.type === "reassign") {
      return {
        node: result.node,
        pathNodes
      };
    }

    node = result.node;
  }

  return null;
}

function isInside({ inner, outer }) {
  return outer.range[0] <= inner.range[0] && inner.range[1] <= outer.range[1];
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [
      {
        type: "object",
        properties: {
          props: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      assignmentToReactiveValue: "Assignment to reactive value '{{name}}'.",
      assignmentToReactiveValueProp: "Assignment to property of reactive value '{{name}}'."
    }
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

    const shouldCheckProps = context.options[0]?.props !== false;
    const { globalScope } = context.sourceCode.scopeManager;
    const toplevelScope = globalScope?.childScopes.find(scope => scope.type === "module") || globalScope;
    if (!toplevelScope) {
      return {};
    }

    return {
      SvelteReactiveStatement(node) {
        const isPlainAssignment =
          node.body.type === "ExpressionStatement" &&
          node.body.expression.type === "AssignmentExpression" &&
          node.body.expression.operator === "=";
        if (!isPlainAssignment) {
          return;
        }

        const assignment = node.body.expression;
        for (const variable of toplevelScope.variables) {
          if (!variable.defs.some(definition => definition.node === assignment)) {
            continue;
          }

          for (const { identifier } of variable.references) {
            const isSkipped =
              isInside({
                inner: identifier,
                outer: assignment.left
              }) || identifier.type === "JSXIdentifier";
            if (isSkipped) {
              continue;
            }

            const reassign = getReassignData(identifier);
            if (!reassign || (!shouldCheckProps && reassign.pathNodes.length)) {
              continue;
            }

            context.report({
              node: reassign.node,
              messageId: reassign.pathNodes.length ? "assignmentToReactiveValueProp" : "assignmentToReactiveValue",
              data: {
                name: identifier.name
              }
            });
          }
        }
      }
    };
  }
};
