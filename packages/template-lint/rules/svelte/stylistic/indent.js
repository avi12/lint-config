import { defineVisitor } from "#template-lint/src/support/svelte/indent/index.js";

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    fixable: "whitespace",
    schema: [
      {
        type: "object",
        properties: {
          indent: {
            anyOf: [
              {
                type: "integer",
                minimum: 1
              },
              { enum: ["tab"] }
            ]
          },
          indentScript: {
            type: "boolean"
          },
          switchCase: {
            type: "integer",
            minimum: 0
          },
          alignAttributesVertically: {
            type: "boolean"
          },
          ignoredNodes: {
            type: "array",
            items: {
              allOf: [
                { type: "string" },
                {
                  not: {
                    type: "string",
                    pattern: ":exit$"
                  }
                },
                {
                  not: {
                    type: "string",
                    pattern: "^\\s*$"
                  }
                }
              ]
            },
            uniqueItems: true,
            additionalItems: false
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unexpectedChar: "Expected {{expected}} character, but found {{actual}} character.",
      unexpectedIndentation:
        "Expected indentation of {{expectedIndent}} {{expectedUnit}}{{expectedIndentPlural}} but found {{actualIndent}} {{actualUnit}}{{actualIndentPlural}}."
    },
    type: "layout"
  },
  create(context) {
    return defineVisitor({
      context,
      defaultOptions: {}
    });
  }
};
