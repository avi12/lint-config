import { isModuleScript } from "#template-lint/src/support/svelte/ast-utils.js";
import { shouldRunInKit } from "#template-lint/src/support/svelte/svelte-kit-context.js";

const CONDITIONS = [{ svelteKitFileTypes: ["+page.svelte", "+error.svelte", "+layout.svelte"] }];

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      unexpected: "disallow exporting load functions in `*.svelte` module in SvelteKit page components."
    },
    type: "problem",
    conditions: CONDITIONS
  },
  create(context) {
    if (
      !shouldRunInKit({
        context,
        conditions: CONDITIONS
      })
    ) {
      return {};
    }

    let isModule = false;
    return {
      "Program > SvelteScriptElement"(node) {
        isModule = isModuleScript(node);
      },
      "Program > SvelteScriptElement:exit"() {
        isModule = false;
      },
      ':matches(ExportNamedDeclaration > FunctionDeclaration, ExportNamedDeclaration > VariableDeclaration > VariableDeclarator) > Identifier.id[name="load"]'(
        node
      ) {
        if (isModule) {
          context.report({
            node,
            loc: node.loc,
            messageId: "unexpected"
          });
        }
      }
    };
  }
};
