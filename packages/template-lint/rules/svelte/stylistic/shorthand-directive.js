import { getAttributeValueQuoteAndRange } from "#template-lint/src/support/svelte/ast-utils.js";

const SHORTHAND_KINDS = new Set(["Binding", "Class"]);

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
      expectedShorthand: "Expected shorthand directive.",
      expectedRegular: "Expected regular directive syntax."
    },
    type: "layout"
  },
  create(context) {
    const { sourceCode } = context;
    const isAlways = context.options[0]?.prefer !== "never";

    function reportForAlways(node) {
      context.report({
        node,
        messageId: "expectedShorthand",
        *fix(fixer) {
          const quoteAndRange = getAttributeValueQuoteAndRange({
            attribute: node,
            sourceCode
          });
          if (quoteAndRange) {
            yield fixer.remove(sourceCode.getTokenBefore(quoteAndRange.firstToken));
            yield fixer.removeRange(quoteAndRange.range);
          }
        }
      });
    }

    function reportForNever(node) {
      context.report({
        node,
        messageId: "expectedRegular",
        fix: fixer => fixer.insertTextAfter(node.key.name, `={${node.key.name.name}}`)
      });
    }

    function verify(node) {
      if (isAlways && !node.shorthand) {
        reportForAlways(node);
        return;
      }

      if (!isAlways && node.shorthand) {
        reportForNever(node);
      }
    }

    return {
      SvelteDirective(node) {
        const { expression } = node;
        const isCandidate =
          SHORTHAND_KINDS.has(node.kind) && expression?.type === "Identifier" && node.key.name.name === expression.name;
        if (isCandidate) {
          verify(node);
        }
      },
      SvelteStyleDirective(node) {
        if (!isAlways) {
          verify(node);
          return;
        }

        if (node.shorthand || node.value.length !== 1) {
          return;
        }

        const [expression] = node.value;
        const isSameIdentifier =
          expression.type === "SvelteMustacheTag" &&
          expression.expression.type === "Identifier" &&
          expression.expression.name === node.key.name.name;
        if (isSameIdentifier) {
          reportForAlways(node);
        }
      }
    };
  }
};
