import { iterateStyleDeclarationSets } from "#template-lint/src/support/svelte/style-attribute.js";

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      unexpected: "Duplicate property '{{name}}'."
    }
  },
  create(context) {
    return {
      SvelteStartTag(node) {
        const reported = new Set();
        const previousDeclarations = new Map();
        for (const { decls } of iterateStyleDeclarationSets({
          attributes: node.attributes,
          context
        })) {
          for (const declaration of decls) {
            const already = previousDeclarations.get(declaration.prop);
            if (!already) {
              continue;
            }

            for (const duplicate of [already, declaration].filter(candidate => !reported.has(candidate))) {
              context.report({
                node,
                loc: duplicate.loc,
                messageId: "unexpected",
                data: {
                  name: duplicate.prop
                }
              });
              reported.add(duplicate);
            }
          }

          for (const declaration of decls) {
            previousDeclarations.set(declaration.prop, declaration);
          }
        }
      }
    };
  }
};
