import { findVariable, isThis } from "#template-lint/src/support/vue/ast/ast.js";
import { defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

function isVueNextTickImport(definition) {
  return (
    definition.type === "ImportBinding" &&
    definition.node.type === "ImportSpecifier" &&
    definition.node.imported.type === "Identifier" &&
    definition.node.imported.name === "nextTick" &&
    definition.node.parent.type === "ImportDeclaration" &&
    definition.node.parent.source.value === "vue"
  );
}

function getVueNextTickNode({ identifier, context }) {
  const { parent } = identifier;
  const isMemberNextTick =
    parent.type === "MemberExpression" &&
    ((identifier.name === "$nextTick" &&
      isThis({
        node: parent.object,
        context
      })) ||
      (identifier.name === "nextTick" && parent.object.type === "Identifier" && parent.object.name === "Vue"));
  if (isMemberNextTick) {
    return parent;
  }

  const variable = findVariable({
    context,
    node: identifier
  });
  const isImported = variable != null && variable.defs.length === 1 && isVueNextTickImport(variable.defs[0]);
  return isImported ? identifier : undefined;
}

function isPromiseCombinator(callExpression) {
  const outer = callExpression.parent.parent;
  return (
    outer.type === "CallExpression" &&
    outer.callee.type === "MemberExpression" &&
    outer.callee.object.type === "Identifier" &&
    outer.callee.object.name === "Promise" &&
    outer.callee.property.type === "Identifier"
  );
}

function isAwaitedPromise(callExpression) {
  const { parent } = callExpression;
  switch (parent.type) {
    case "AwaitExpression":
    case "ReturnStatement":
    case "VariableDeclarator":
    case "AssignmentExpression":
      return true;
    case "ArrowFunctionExpression":
      return parent.body === callExpression;
    case "MemberExpression":
      return parent.property.type === "Identifier" && parent.property.name === "then";
    case "ArrayExpression":
      return isPromiseCombinator(callExpression);
    default:
      return false;
  }
}

/** eslint-plugin-vue's `vue/valid-next-tick` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `nextTick` function calls",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-next-tick.html"
    },
    fixable: "code",
    hasSuggestions: true,
    schema: [],
    messages: {
      shouldBeFunction: "`nextTick` is a function.",
      missingCallbackOrAwait: "Await the Promise returned by `nextTick` or pass a callback function.",
      addAwait: "Add missing `await` statement.",
      tooManyParameters: "`nextTick` expects zero or one parameters.",
      eitherAwaitOrCallback: "Either await the Promise or pass a callback function to `nextTick`."
    }
  },
  create(context) {
    function checkCall({ node, callExpression }) {
      const isAwaited = isAwaitedPromise(callExpression);
      if (callExpression.arguments.length === 0) {
        if (!isAwaited) {
          context.report({
            node,
            messageId: "missingCallbackOrAwait",
            suggest: [
              {
                messageId: "addAwait",
                fix: fixer => fixer.insertTextBefore(callExpression, "await ")
              }
            ]
          });
        }

        return;
      }

      if (callExpression.arguments.length > 1) {
        context.report({
          node,
          messageId: "tooManyParameters"
        });
        return;
      }

      if (isAwaited) {
        context.report({
          node,
          messageId: "eitherAwaitOrCallback"
        });
      }
    }
    return defineVueVisitor({
      context,
      visitor: {
        Identifier(node) {
          const nextTickNode = getVueNextTickNode({
            identifier: node,
            context
          });
          if (!nextTickNode?.parent) {
            return;
          }

          let parentNode = nextTickNode.parent;
          if (parentNode.type === "ConditionalExpression") {
            parentNode = parentNode.parent;
          }

          const isIgnored =
            (parentNode.type === "CallExpression" && parentNode.callee !== nextTickNode) ||
            parentNode.type === "VariableDeclarator" ||
            parentNode.type === "AssignmentExpression";
          if (isIgnored) {
            return;
          }

          if (parentNode.type !== "CallExpression") {
            context.report({
              node,
              messageId: "shouldBeFunction",
              fix: fixer => fixer.insertTextAfter(node, "()")
            });
            return;
          }

          checkCall({
            node,
            callExpression: parentNode
          });
        }
      }
    });
  }
};
