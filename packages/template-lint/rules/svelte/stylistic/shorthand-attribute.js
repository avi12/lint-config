import { getAttributeValueQuoteAndRange } from "#template-lint/src/support/svelte/ast-utils.js";

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    fixable: "code",
    schema: [
      {
        type: "object",
        properties: {
          prefer: {
            enum: ["always", "never"]
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      expectedShorthand: "Expected shorthand attribute.",
      expectedRegular: "Expected regular attribute syntax."
    },
    type: "layout"
  },
  create(context) {
    const { sourceCode } = context;
    const isAlways = context.options[0]?.prefer !== "never";
    if (!isAlways) {
      return {
        SvelteShorthandAttribute(node) {
          context.report({
            node,
            messageId: "expectedRegular",
            fix: fixer => fixer.insertTextBefore(node, `${node.key.name}=`)
          });
        }
      };
    }

    return {
      SvelteAttribute(node) {
        if (node.value.length !== 1) {
          return;
        }

        const [value] = node.value;
        const isSameIdentifier =
          value.type === "SvelteMustacheTag" &&
          value.expression.type === "Identifier" &&
          node.key.name === value.expression.name;
        if (!isSameIdentifier) {
          return;
        }

        context.report({
          node,
          messageId: "expectedShorthand",
          *fix(fixer) {
            const quoteAndRange = getAttributeValueQuoteAndRange({
              attribute: node,
              sourceCode
            });
            if (!quoteAndRange) {
              return;
            }

            if (quoteAndRange.quote === "unquoted") {
              yield fixer.removeRange([node.range[0], quoteAndRange.range[0]]);
              return;
            }

            yield fixer.removeRange([node.range[0], quoteAndRange.firstToken.range[1]]);
            yield fixer.remove(quoteAndRange.lastToken);
          }
        });
      }
    };
  }
};
