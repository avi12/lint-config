import { all as allKnownCssProperties } from "known-css-properties";

import { hasVendorPrefix } from "#template-lint/src/support/svelte/css-vendor-prefix.js";
import { toRegExp } from "#template-lint/src/support/svelte/regexp.js";

const KNOWN_PROPERTIES = new Set(allKnownCssProperties);

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [
      {
        type: "object",
        properties: {
          ignoreProperties: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true,
            minItems: 1
          },
          ignorePrefixed: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unknown: "Unexpected unknown style directive property '{{property}}'."
    }
  },
  create(context) {
    const ignoreProperties = (context.options[0]?.ignoreProperties ?? []).map(toRegExp);
    const isPrefixedIgnored = context.options[0]?.ignorePrefixed ?? true;

    function isValidName(name) {
      return (
        name.startsWith("--") ||
        KNOWN_PROPERTIES.has(name) ||
        ignoreProperties.some(pattern => pattern.test(name)) ||
        (isPrefixedIgnored && hasVendorPrefix(name))
      );
    }

    return {
      SvelteStyleDirective(node) {
        const property = node.key.name;
        if (isValidName(property.name)) {
          return;
        }

        context.report({
          node: property,
          messageId: "unknown",
          data: {
            property: property.name
          }
        });
      }
    };
  }
};
