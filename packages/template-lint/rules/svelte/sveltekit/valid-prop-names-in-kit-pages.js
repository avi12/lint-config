import { isModuleScript } from "#template-lint/src/support/svelte/ast-utils.js";
import { getSvelteContext } from "#template-lint/src/support/svelte/svelte-context.js";
import { getSvelteKitContext, shouldRunInKit } from "#template-lint/src/support/svelte/svelte-kit-context.js";

const CONDITIONS = [{ svelteKitFileTypes: ["+page.svelte", "+layout.svelte", "+error.svelte"] }];
const PAGE_PROP_NAMES = ["data", "form", "params", "snapshot"];
const LEGACY_PAGE_PROP_NAMES = [...PAGE_PROP_NAMES, "errors"];
const PROP_NAMES_BY_FILE_TYPE = {
  "+layout.svelte": [...PAGE_PROP_NAMES, "children"],
  "+error.svelte": ["error"]
};
const SVELTE_5 = "5";

function checkProp({ node, context, expectedPropNames }) {
  if (node.id.type !== "ObjectPattern") {
    return;
  }

  for (const property of node.id.properties) {
    const isUnexpected =
      property.type === "Property" &&
      property.key.type === "Identifier" &&
      !expectedPropNames.includes(property.key.name);
    if (isUnexpected) {
      context.report({
        node: property.key,
        loc: property.key.loc,
        messageId: "unexpected"
      });
    }
  }
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      unexpected: "disallow invalid props in SvelteKit route components."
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

    const isSvelte5 = getSvelteContext(context).svelteVersion === SVELTE_5;
    const fileType = getSvelteKitContext(context).svelteKitFileType;
    const expectedPropNames = (isSvelte5 && PROP_NAMES_BY_FILE_TYPE[fileType]) || PAGE_PROP_NAMES;
    let isScript = false;
    return {
      "Program > SvelteScriptElement"(node) {
        isScript = !isModuleScript(node);
      },
      "Program > SvelteScriptElement:exit"() {
        isScript = false;
      },
      "ExportNamedDeclaration > VariableDeclaration > VariableDeclarator"(node) {
        if (!isScript) {
          return;
        }

        if (node.id.type !== "Identifier") {
          checkProp({
            node,
            context,
            expectedPropNames: LEGACY_PAGE_PROP_NAMES
          });
          return;
        }

        if (!LEGACY_PAGE_PROP_NAMES.includes(node.id.name)) {
          context.report({
            node,
            loc: node.loc,
            messageId: "unexpected"
          });
        }
      },
      "VariableDeclaration > VariableDeclarator"(node) {
        const isPropsCall =
          node.init?.type === "CallExpression" &&
          node.init.callee?.type === "Identifier" &&
          node.init.callee?.name === "$props";
        if (isScript && isPropsCall) {
          checkProp({
            node,
            context,
            expectedPropNames
          });
        }
      }
    };
  }
};
