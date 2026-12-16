import { getScope } from "#template-lint/src/support/svelte/ast-utils.js";

function contains({ outer, inner }) {
  return Boolean(outer) && outer.range[0] <= inner.range[0] && inner.range[1] <= outer.range[1];
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      keyUseEachVars: "Expected key to use the variables which are defined by the `{#each}` block."
    },
    type: "suggestion"
  },
  create(context) {
    return {
      SvelteEachBlock(node) {
        if (node.key == null) {
          return;
        }

        const scope = getScope({
          context,
          node: node.key
        });
        for (const variable of scope.variables) {
          const isEachVariable = variable.defs.some(
            definition =>
              contains({
                outer: node.context,
                inner: definition.name
              }) ||
              contains({
                outer: node.index,
                inner: definition.name
              }) ||
              contains({
                outer: node.expression,
                inner: definition.name
              })
          );
          if (!isEachVariable) {
            continue;
          }

          const isUsedByKey = variable.references.some(reference =>
            contains({
              outer: node.key,
              inner: reference.identifier
            })
          );
          if (isUsedByKey) {
            return;
          }
        }

        context.report({
          node: node.key,
          messageId: "keyUseEachVars"
        });
      }
    };
  }
};
