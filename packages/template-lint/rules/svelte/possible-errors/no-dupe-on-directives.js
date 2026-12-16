import { createDuplicateDirectiveVisitors } from "#template-lint/src/support/svelte/duplicate-directives.js";

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      duplication: "This `on:{{type}}` directive is the same and duplicate directives in L{{lineNo}}."
    }
  },
  create(context) {
    return createDuplicateDirectiveVisitors({
      context,
      kind: "EventHandler",
      keyOf: node => node.key.name.name,
      dataOf: type => ({ type })
    });
  }
};
