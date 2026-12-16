const INTERNAL_MODULE = "svelte/internal";

function isSvelteInternal(value) {
  return value === INTERNAL_MODULE || value.startsWith(`${INTERNAL_MODULE}/`);
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      unexpected: "Using svelte/internal is prohibited. This will be removed in Svelte 6."
    },
    type: "problem"
  },
  create(context) {
    function reportSourced(node) {
      if (node.source && isSvelteInternal(node.source.value)) {
        context.report({
          node,
          messageId: "unexpected"
        });
      }
    }

    return {
      ImportDeclaration: reportSourced,
      ExportNamedDeclaration: reportSourced,
      ExportAllDeclaration: reportSourced,
      ImportExpression(node) {
        const isInternalLiteral =
          node.source?.type === "Literal" &&
          typeof node.source.value === "string" &&
          isSvelteInternal(node.source.value);
        if (isInternalLiteral) {
          context.report({
            node,
            messageId: "unexpected"
          });
        }
      }
    };
  }
};
