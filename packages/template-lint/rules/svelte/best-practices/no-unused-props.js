/**
 * eslint-plugin-svelte's `no-unused-props` reads the TypeScript type checker and does nothing without full type
 * information; the template linter never runs type-aware, so the rule keeps its contract and reports nothing.
 * @type {import("eslint").Rule.RuleModule}
 */
export default {
  meta: {
    schema: [
      {
        type: "object",
        properties: {
          checkImportedTypes: {
            type: "boolean",
            default: false
          },
          ignoreTypePatterns: {
            type: "array",
            items: {
              type: "string"
            },
            default: []
          },
          ignorePropertyPatterns: {
            type: "array",
            items: {
              type: "string"
            },
            default: []
          },
          allowUnusedNestedProperties: {
            type: "boolean",
            default: false
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unusedProp: "'{{name}}' is an unused Props property.",
      unusedNestedProp: "'{{name}}' in '{{parent}}' is an unused property.",
      unusedIndexSignature:
        "Index signature is unused. Consider using rest operator (...) to capture remaining properties."
    },
    type: "suggestion"
  },
  create() {
    return {};
  }
};
