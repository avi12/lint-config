const QUOTES = new Set(['"', "'", "`"]);
const ESCAPE_LETTERS = "nrvtbfux";
const LINE_BREAK = /[\n\r]/u;
const EDGE_SPACE = /^\s|\s$/u;
const ESCAPED_CHARACTER = /\\([\s\S])/gu;

function stripQuotes(text) {
  const isQuoted = QUOTES.has(text[0]) && text.endsWith(text[0]);
  return isQuoted ? text.slice(1, -1) : null;
}

function literalValuesOf({ expression, sourceCode }) {
  if (expression.type === "Literal") {
    return typeof expression.value === "string"
      ? {
          stringValue: expression.value,
          rawValue: sourceCode.getText(expression).slice(1, -1)
        }
      : null;
  }

  const isPlainTemplate = expression.type === "TemplateLiteral" && !expression.expressions.length;
  if (!isPlainTemplate) {
    return null;
  }

  const [quasi] = expression.quasis;
  return {
    stringValue: quasi.value.cooked,
    rawValue: quasi.value.raw
  };
}

function hasEscapeSequence({ rawValue, stringValue }) {
  if (rawValue === stringValue) {
    return false;
  }

  const characters = [...rawValue];
  for (let character = characters.shift(); character; character = characters.shift()) {
    if (character !== "\\") {
      continue;
    }

    character = characters.shift();

    const isEscapeLetter = character == null || ESCAPE_LETTERS.includes(character);
    if (isEscapeLetter) {
      return true;
    }
  }

  return false;
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    fixable: "code",
    schema: [
      {
        type: "object",
        properties: {
          ignoreIncludesComment: {
            type: "boolean"
          },
          ignoreStringEscape: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unexpected: "Unexpected mustache interpolation with a string literal value."
    },
    type: "suggestion"
  },
  create(context) {
    const options = context.options[0] || {};
    const shouldIgnoreIncludesComment = Boolean(options.ignoreIncludesComment);
    const shouldIgnoreStringEscape = Boolean(options.ignoreStringEscape);
    const { sourceCode } = context;

    function fixAttributeValue({ fixer, node, unescaped }) {
      const { parent } = node;
      const separator = sourceCode.text.slice(parent.key.range[1], parent.value[0].range[0]);
      if (separator.endsWith('"')) {
        return fixer.replaceText(node, unescaped.replace(/"/gu, "&quot;"));
      }

      if (separator.endsWith("'")) {
        return fixer.replaceText(node, unescaped.replace(/'/gu, "&apos;"));
      }

      return [
        fixer.insertTextBefore(parent.value[0], '"'),
        fixer.replaceText(node, unescaped.replace(/"/gu, "&quot;")),
        fixer.insertTextAfter(parent.value.at(-1), '"')
      ];
    }

    function verify(node) {
      if (node.kind === "raw") {
        return;
      }

      const { expression } = node;
      const values = literalValuesOf({
        expression,
        sourceCode
      });
      if (!values) {
        return;
      }

      const { rawValue } = values;
      const hasComment = sourceCode
        .getTokens(node, { includeComments: true })
        .some(token => token.type === "Block" || token.type === "Line");
      if (shouldIgnoreIncludesComment && hasComment) {
        return;
      }

      const isMultilineTemplate = expression.type === "TemplateLiteral" && LINE_BREAK.test(rawValue);
      const isSkipped = isMultilineTemplate || rawValue.includes("{");
      if (isSkipped) {
        return;
      }

      const hasEscape = hasEscapeSequence(values);
      if (shouldIgnoreStringEscape && hasEscape) {
        return;
      }

      context.report({
        node,
        messageId: "unexpected",
        fix(fixer) {
          if (hasComment || hasEscape) {
            return null;
          }

          const text = stripQuotes(sourceCode.getText(expression));
          const isUnfixable = text == null || text.includes("\n") || EDGE_SPACE.test(text);
          if (isUnfixable) {
            return null;
          }

          const unescaped = text.replace(ESCAPED_CHARACTER, "$1");
          const isAttributeValue =
            node.parent.type === "SvelteAttribute" || node.parent.type === "SvelteStyleDirective";
          if (isAttributeValue) {
            return fixAttributeValue({
              fixer,
              node,
              unescaped
            });
          }

          return fixer.replaceText(node, unescaped.replace(/</gu, "&lt;").replace(/>/gu, "&gt;"));
        }
      });
    }

    return {
      SvelteMustacheTag: verify
    };
  }
};
