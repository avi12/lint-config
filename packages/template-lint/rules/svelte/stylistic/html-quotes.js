import { getAttributeValueQuoteAndRange, getMustacheTokens } from "#template-lint/src/support/svelte/ast-utils.js";

const QUOTE_CHARS = {
  double: '"',
  single: "'"
};
const QUOTE_NAMES = {
  double: "double quotes",
  single: "single quotes",
  unquoted: "unquoted"
};
const UNQUOTED = "unquoted";
const INVALID_UNQUOTED_IN_HTML = /[\s"'<=>`]/u;

/** The messageId and final quote for a value enclosed by `quote` when `prefer` is wanted; null when it must stay */
function judgeQuote({ quote, prefer, contentText }) {
  if (quote !== UNQUOTED) {
    if (prefer === UNQUOTED) {
      return {
        messageId: "unexpectedEnclosed",
        expectedQuote: prefer
      };
    }

    return contentText.slice(1, -1).includes(QUOTE_CHARS[prefer])
      ? null
      : {
          messageId: "expectedEnclosedBy",
          expectedQuote: prefer
        };
  }

  const hasDoubleQuote = contentText.includes('"');
  const hasSingleQuote = contentText.includes("'");
  if (hasDoubleQuote && hasSingleQuote) {
    return null;
  }

  if (hasDoubleQuote && prefer === "double") {
    return {
      messageId: "expectedEnclosed",
      expectedQuote: "single"
    };
  }

  if (hasSingleQuote && prefer === "single") {
    return {
      messageId: "expectedEnclosed",
      expectedQuote: "double"
    };
  }

  return {
    messageId: "expectedEnclosedBy",
    expectedQuote: prefer
  };
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    fixable: "code",
    schema: [
      {
        type: "object",
        properties: {
          prefer: {
            enum: ["double", "single"]
          },
          dynamic: {
            type: "object",
            properties: {
              quoted: {
                type: "boolean"
              },
              avoidInvalidUnquotedInHTML: {
                type: "boolean"
              }
            },
            additionalProperties: false
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      expectedEnclosed: "Expected to be enclosed by quotes.",
      expectedEnclosedBy: "Expected to be enclosed by {{kind}}.",
      unexpectedEnclosed: "Unexpected to be enclosed by any quotes."
    },
    type: "layout"
  },
  create(context) {
    const { sourceCode } = context;
    const preferQuote = context.options[0]?.prefer ?? "double";
    const dynamicQuote = context.options[0]?.dynamic?.quoted ? preferQuote : UNQUOTED;
    const avoidInvalidUnquotedInHTML = Boolean(context.options[0]?.dynamic?.avoidInvalidUnquotedInHTML);

    function verifyQuote({ prefer, quoteAndRange }) {
      if (!quoteAndRange || quoteAndRange.quote === prefer) {
        return;
      }

      const { quote, range } = quoteAndRange;
      const verdict = judgeQuote({
        quote,
        prefer,
        contentText: sourceCode.text.slice(...range)
      });
      if (!verdict) {
        return;
      }

      const { messageId, expectedQuote } = verdict;
      context.report({
        loc: {
          start: sourceCode.getLocFromIndex(range[0]),
          end: sourceCode.getLocFromIndex(range[1])
        },
        messageId,
        data: {
          kind: QUOTE_NAMES[expectedQuote]
        },
        *fix(fixer) {
          const isQuoting = expectedQuote !== UNQUOTED;
          if (isQuoting) {
            yield fixer.insertTextBeforeRange([range[0], range[0]], QUOTE_CHARS[expectedQuote]);
          }

          if (quote !== UNQUOTED) {
            yield fixer.removeRange([range[0], range[0] + 1]);
            yield fixer.removeRange([range[1] - 1, range[1]]);
          }

          if (isQuoting) {
            yield fixer.insertTextAfterRange([range[1], range[1]], QUOTE_CHARS[expectedQuote]);
          }
        }
      });
    }

    function preferenceForDynamic(text) {
      const isInvalidUnquoted = avoidInvalidUnquotedInHTML && INVALID_UNQUOTED_IN_HTML.test(text);
      return isInvalidUnquoted ? preferQuote : dynamicQuote;
    }

    return {
      "SvelteAttribute, SvelteStyleDirective"(node) {
        const isSingleMustache = node.value.length === 1 && node.value[0].type === "SvelteMustacheTag";
        if (isSingleMustache) {
          const text = sourceCode.text.slice(...node.value[0].range);
          verifyQuote({
            prefer: preferenceForDynamic(text),
            quoteAndRange: getAttributeValueQuoteAndRange({
              attribute: node,
              sourceCode
            })
          });
          return;
        }

        if (node.value.length >= 1) {
          verifyQuote({
            prefer: preferQuote,
            quoteAndRange: getAttributeValueQuoteAndRange({
              attribute: node,
              sourceCode
            })
          });
        }
      },
      "SvelteDirective, SvelteSpecialDirective"(node) {
        if (node.expression == null) {
          return;
        }

        const isShorthand =
          node.key.range[0] <= node.expression.range[0] && node.expression.range[1] <= node.key.range[1];
        if (isShorthand) {
          return;
        }

        const mustacheTokens = getMustacheTokens({
          node,
          sourceCode
        });
        if (!mustacheTokens) {
          return;
        }

        const text = sourceCode.text.slice(mustacheTokens.openToken.range[0], mustacheTokens.closeToken.range[1]);
        verifyQuote({
          prefer: preferenceForDynamic(text),
          quoteAndRange: getAttributeValueQuoteAndRange({
            attribute: node,
            sourceCode
          })
        });
      }
    };
  }
};
