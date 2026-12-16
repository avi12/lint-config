import { ReferenceTracker } from "@eslint-community/eslint-utils";

import { getLangValue, isTypeScriptLang } from "#template-lint/src/support/svelte/script-lang.js";
import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [{ svelteVersions: ["3/4"] }];

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      missingTypeParameter: "Type parameters missing for the `createEventDispatcher` function call."
    },
    type: "suggestion"
  },
  create(context) {
    if (
      !shouldRun({
        context,
        conditions: CONDITIONS
      })
    ) {
      return {};
    }

    let isTypeScript = false;
    return {
      SvelteScriptElement(node) {
        if (isTypeScriptLang(getLangValue(node))) {
          isTypeScript = true;
        }
      },
      "Program:exit"() {
        if (!isTypeScript) {
          return;
        }

        const referenceTracker = new ReferenceTracker(context.sourceCode.scopeManager.globalScope);
        for (const { node } of referenceTracker.iterateEsmReferences({
          svelte: {
            [ReferenceTracker.ESM]: true,
            createEventDispatcher: {
              [ReferenceTracker.CALL]: true
            }
          }
        })) {
          const isUntyped = (node.typeArguments ?? node.typeParameters) === undefined;
          if (isUntyped) {
            context.report({
              node,
              messageId: "missingTypeParameter"
            });
          }
        }
      }
    };
  }
};
