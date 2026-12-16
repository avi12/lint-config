import { getStringLiteralValue, isStringLiteral } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const DOUBLE_QUOTES = /"/gu;
const SINGLE_QUOTES = /'/gu;
const ESCAPE_LETTERS = "nrvtbfux";

function hasEscapeSequence({ rawValue, stringValue }) {
  if (rawValue === stringValue) {
    return false;
  }

  const characters = [...rawValue];
  for (let i = 0; i < characters.length; i++) {
    if (characters[i] !== "\\") {
      continue;
    }

    i++;
    const escaped = characters[i];
    if (escaped === undefined || ESCAPE_LETTERS.includes(escaped)) {
      return true;
    }
  }

  return false;
}

function quotedValue({ quoteChar, stringValue }) {
  if (quoteChar === '"') {
    return quoteChar + stringValue.replaceAll(DOUBLE_QUOTES, "&quot;") + quoteChar;
  }

  if (quoteChar === "'") {
    return quoteChar + stringValue.replaceAll(SINGLE_QUOTES, "&apos;") + quoteChar;
  }

  return stringValue.replaceAll(DOUBLE_QUOTES, "&quot;").replaceAll(SINGLE_QUOTES, "&apos;");
}

/** eslint-plugin-vue's `vue/no-useless-v-bind`: `:attr="'literal'"`, fixed to a plain attribute */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow unnecessary `v-bind` directives"
    },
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
      unexpected: "Unexpected `v-bind` with a string literal value."
    }
  },
  create(context) {
    const { ignoreIncludesComment: shouldIgnoreComment, ignoreStringEscape: shouldIgnoreEscape } =
      context.options[0] || {};
    const { sourceCode } = context;
    function verify(node) {
      const { value, key } = node;
      const isPlainBinding = value && key.modifiers.length === 0;
      if (!isPlainBinding) {
        return;
      }

      const { expression } = value;
      if (!expression || !isStringLiteral(expression)) {
        return;
      }

      const stringValue = getStringLiteralValue({ node: expression });
      if (stringValue === null) {
        return;
      }

      const rawValue =
        expression.type === "Literal" ? sourceCode.getText(expression).slice(1, -1) : expression.quasis[0].value.raw;
      const hasComment = sourceCode.parserServices
        .getTemplateBodyTokenStore()
        .getTokens(value, { includeComments: true })
        .some(token => token.type === "Block" || token.type === "Line");
      if (shouldIgnoreComment && hasComment) {
        return;
      }

      const hasEscape = hasEscapeSequence({
        rawValue,
        stringValue
      });
      if (shouldIgnoreEscape && hasEscape) {
        return;
      }

      context.report({
        node,
        messageId: "unexpected",
        *fix(fixer) {
          if (hasComment || hasEscape) {
            return;
          }

          const quoteChar = sourceCode.getText(value)[0];
          const isShorthand = key.name.rawName === ":";
          yield fixer.removeRange([key.name.range[0], key.name.range[1] + (isShorthand ? 0 : 1)]);
          yield fixer.replaceText(
            value,
            quotedValue({
              quoteChar,
              stringValue
            })
          );
        }
      });
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='bind'][key.argument!=null]": verify
      }
    });
  }
};
