import { getAttributeKeyText } from "#template-lint/src/support/svelte/ast-utils.js";
import { createDuplicateDirectiveVisitors } from "#template-lint/src/support/svelte/duplicate-directives.js";

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      duplication: "This `{{keyText}}` directive is the same and duplicate directives in L{{lineNo}}."
    }
  },
  create(context) {
    return createDuplicateDirectiveVisitors({
      context,
      kind: "Action",
      keyOf: node =>
        getAttributeKeyText({
          node,
          context
        }),
      dataOf: keyText => ({ keyText })
    });
  }
};
