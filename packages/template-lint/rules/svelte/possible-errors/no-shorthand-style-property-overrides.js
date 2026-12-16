import { getVendorPrefix, stripVendorPrefix } from "#template-lint/src/support/svelte/css-vendor-prefix.js";
import { SHORTHAND_PROPERTIES } from "#template-lint/src/support/svelte/shorthand-properties.js";
import { iterateStyleDeclarationSets } from "#template-lint/src/support/svelte/style-attribute.js";

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      unexpected: "Unexpected shorthand '{{shorthand}}' after '{{original}}'."
    }
  },
  create(context) {
    return {
      SvelteStartTag(node) {
        const previousProperties = new Set();
        for (const { decls } of iterateStyleDeclarationSets({
          attributes: node.attributes,
          context
        })) {
          for (const declaration of decls) {
            const longhandProperties = SHORTHAND_PROPERTIES.get(stripVendorPrefix(declaration.prop)) ?? [];
            const prefix = getVendorPrefix(declaration.prop);
            const overridden = longhandProperties
              .map(longhandProperty => prefix + longhandProperty)
              .filter(original => previousProperties.has(original));
            for (const original of overridden) {
              context.report({
                node,
                loc: declaration.loc,
                messageId: "unexpected",
                data: {
                  shorthand: declaration.prop,
                  original
                }
              });
            }
          }

          for (const declaration of decls) {
            previousProperties.add(declaration.prop);
          }
        }
      }
    };
  }
};
