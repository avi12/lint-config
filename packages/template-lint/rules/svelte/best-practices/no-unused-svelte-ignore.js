import {
  getSvelteIgnoreItems,
  RUNTIME_WARNING_CODES
} from "#template-lint/src/support/svelte/compile-warnings/ignore-comments.js";
import { getSvelteCompileWarnings } from "#template-lint/src/support/svelte/compile-warnings/warnings.js";

function isRuntimeWarningIgnore({ item, isRunes }) {
  if (isRunes) {
    return item.readInRunesMode && RUNTIME_WARNING_CODES.has(item.code);
  }

  return RUNTIME_WARNING_CODES.has(item.codeForV5);
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      unused: "svelte-ignore comment is used, but not warned",
      missingCode: "svelte-ignore comment must include the code"
    },
    type: "suggestion"
  },
  create(context) {
    const { sourceCode } = context;
    if (!sourceCode.parserServices.isSvelte) {
      return {};
    }

    const ignoreComments = [];
    for (const item of getSvelteIgnoreItems(context)) {
      if (item.code == null) {
        context.report({
          node: item.token,
          messageId: "missingCode"
        });
      } else {
        ignoreComments.push(item);
      }
    }

    if (!ignoreComments.length) {
      return {};
    }

    const warnings = getSvelteCompileWarnings(context);
    if (warnings.kind === "error") {
      return {};
    }

    const isRunes = Boolean(warnings.runes);
    for (const unused of warnings.unusedIgnores) {
      if (
        isRuntimeWarningIgnore({
          item: unused,
          isRunes
        })
      ) {
        continue;
      }

      context.report({
        loc: {
          start: sourceCode.getLocFromIndex(unused.range[0]),
          end: sourceCode.getLocFromIndex(unused.range[1])
        },
        messageId: "unused"
      });
    }

    return {};
  }
};
