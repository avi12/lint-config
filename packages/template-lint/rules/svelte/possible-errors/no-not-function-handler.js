import { createVariableFinder } from "#template-lint/src/support/svelte/ast-utils.js";
import { EVENT_NAMES } from "#template-lint/src/support/svelte/events.js";

const PHRASES = {
  ObjectExpression: "object",
  ArrayExpression: "array",
  ClassExpression: "class",
  Literal(node) {
    if ("regex" in node) {
      return "regex value";
    }

    if ("bigint" in node) {
      return "bigint value";
    }

    return node.value == null ? null : `${typeof node.value} value`;
  },
  TemplateLiteral: "string value"
};

function findRootExpression({ findVariable, node }) {
  if (node.type !== "Identifier") {
    return node;
  }

  const variable = findVariable(node);
  if (variable?.defs.length !== 1) {
    return node;
  }

  const [definition] = variable.defs;
  const isConstWithInit = definition.type === "Variable" && definition.parent.kind === "const" && definition.node.init;
  return isConstWithInit
    ? findRootExpression({
        findVariable,
        node: definition.node.init
      })
    : node;
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      unexpected: "Unexpected {{phrase}} in event handler."
    }
  },
  create(context) {
    function verify(node) {
      if (!node) {
        return;
      }

      const expression = findRootExpression({
        findVariable: createVariableFinder(context),
        node
      });
      if (!Object.hasOwn(PHRASES, expression.type)) {
        return;
      }

      const phraseValue = PHRASES[expression.type];
      const phrase = typeof phraseValue === "function" ? phraseValue(expression) : phraseValue;
      if (phrase == null) {
        return;
      }

      context.report({
        node,
        messageId: "unexpected",
        data: {
          phrase
        }
      });
    }

    return {
      SvelteDirective(node) {
        if (node.kind === "EventHandler") {
          verify(node.expression);
        }
      },
      SvelteAttribute(node) {
        const isEventAttributeWithValues =
          node.key.type === "SvelteName" && EVENT_NAMES.includes(node.key.name) && Array.isArray(node.value);
        if (!isEventAttributeWithValues) {
          return;
        }

        for (const value of node.value) {
          if (value.type === "SvelteMustacheTag") {
            verify(value.expression);
          }
        }
      }
    };
  }
};
