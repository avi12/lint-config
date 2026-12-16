import { VERSION } from "svelte/compiler";

import { getScope } from "#template-lint/src/support/svelte/ast-utils.js";
import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  {
    svelteVersions: ["5"],
    runes: [true, "undetermined"]
  }
];
const MINIMUM_VERSION = [5, 25];

function isSupportedSvelte() {
  const [major, minor] = VERSION.split(".").map(Number);
  return major > MINIMUM_VERSION[0] || (major === MINIMUM_VERSION[0] && minor >= MINIMUM_VERSION[1]);
}

function isEffectOrEffectPre({ callee }) {
  if (callee.type === "Identifier") {
    return callee.name === "$effect";
  }

  return (
    callee.type === "MemberExpression" &&
    callee.object.type === "Identifier" &&
    callee.object.name === "$effect" &&
    callee.property.type === "Identifier" &&
    callee.property.name === "pre"
  );
}

function isSingleStatementFunction(argument) {
  const isFunction = argument.type === "FunctionExpression" || argument.type === "ArrowFunctionExpression";
  if (!isFunction || argument.params.length) {
    return false;
  }

  return argument.body.type === "BlockStatement" && argument.body.body.length === 1;
}

function isIdentifierAssignment(statement) {
  if (statement.type !== "ExpressionStatement") {
    return false;
  }

  const { expression } = statement;
  return (
    expression.type === "AssignmentExpression" && expression.operator === "=" && expression.left.type === "Identifier"
  );
}

function isStateCall(init) {
  return init?.type === "CallExpression" && init.callee.type === "Identifier" && init.callee.name === "$state";
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      unexpected: "Prefer using writable $derived instead of $state and $effect",
      suggestRewrite: "Rewrite $state and $effect to $derived"
    },
    type: "suggestion",
    hasSuggestions: true
  },
  create(context) {
    const isApplicable =
      shouldRun({
        context,
        conditions: CONDITIONS
      }) && isSupportedSvelte();
    if (!isApplicable) {
      return {};
    }

    return {
      CallExpression(node) {
        const isSingleArgumentEffect = isEffectOrEffectPre(node) && node.arguments.length === 1;
        if (!isSingleArgumentEffect) {
          return;
        }

        const [argument] = node.arguments;
        if (!isSingleStatementFunction(argument)) {
          return;
        }

        const [statement] = argument.body.body;
        if (!isIdentifierAssignment(statement)) {
          return;
        }

        const { left, right } = statement.expression;
        const reference = getScope({
          context,
          node: statement
        }).references.find(
          candidate => candidate.identifier.type === "Identifier" && candidate.identifier.name === left.name
        );
        const definition = reference?.resolved?.defs?.[0];
        const isVariableDeclarator = definition?.type === "Variable" && definition.node.type === "VariableDeclarator";
        if (!isVariableDeclarator) {
          return;
        }

        const { init } = definition.node;
        if (!isStateCall(init)) {
          return;
        }

        context.report({
          node: definition.node,
          messageId: "unexpected",
          suggest: [
            {
              messageId: "suggestRewrite",
              fix: fixer => [
                fixer.replaceText(init, `$derived(${context.sourceCode.getText(right)})`),
                fixer.remove(node)
              ]
            }
          ]
        });
      }
    };
  }
};
