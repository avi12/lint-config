import { newCommentDirectives } from "#template-lint/src/support/svelte/comment-directives.js";
import { isRegExp, toRegExp } from "#template-lint/src/support/svelte/regexp.js";

const FILE_START = {
  line: 1,
  column: 0
};

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {},
    type: "problem"
  },
  create(context) {
    const directives = newCommentDirectives({
      context,
      ruleId: "svelte/system"
    });
    if (!directives) {
      return {};
    }

    const ignoreWarnings = context.settings?.svelte?.ignoreWarnings;
    if (ignoreWarnings && !Array.isArray(ignoreWarnings)) {
      context.report({
        loc: FILE_START,
        message: "The `settings.svelte.ignoreWarnings` must be an array."
      });
      return {};
    }

    const ignoreTests = [];
    for (const ignoreWarning of ignoreWarnings ?? []) {
      if (typeof ignoreWarning !== "string") {
        context.report({
          loc: FILE_START,
          message: "The array element in the `settings.svelte.ignoreWarnings` must be a string."
        });
        return {};
      }

      const pattern = isRegExp(ignoreWarning) ? toRegExp(ignoreWarning) : null;
      ignoreTests.push(pattern ? ruleId => pattern.test(ruleId) : ruleId => ruleId === ignoreWarning);
    }

    function isIgnoreRule(ruleId) {
      return ignoreTests.some(isIgnored => isIgnored(ruleId));
    }

    directives.disableBlock({
      pos: FILE_START,
      rule: isIgnoreRule,
      define: {
        loc: FILE_START
      }
    });
    return {
      SvelteScriptElement(node) {
        directives.enableBlock({
          pos: node.startTag.loc.end,
          rule: isIgnoreRule,
          define: {
            loc: node.startTag.loc.end
          }
        });

        if (node.endTag) {
          directives.disableBlock({
            pos: node.endTag.loc.start,
            rule: isIgnoreRule,
            define: {
              loc: node.endTag.loc.start
            }
          });
        }
      }
    };
  }
};
