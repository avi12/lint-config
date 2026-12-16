import { newCommentDirectives } from "#template-lint/src/support/svelte/comment-directives.js";

const COMMENT_DIRECTIVE_BLOCK = /^\s*(eslint-(?:en|dis)able)(?:\s+|$)/u;
const COMMENT_DIRECTIVE_LINE = /^\s*(eslint-disable(?:-next)?-line)(?:\s+|$)/u;
const DIRECTIVE_DESCRIPTION = /\s-{2,}\s/u;
const RULE_LIST_ENTRY = /([^\s,]+)[\s,]*/gu;
const HTML_COMMENT_OPENING_LENGTH = 4;
const DISABLE = "eslint-disable";
const DISABLE_LINE = "eslint-disable-line";
function ALL_RULES() {
  return true;
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [
      {
        type: "object",
        properties: {
          reportUnusedDisableDirectives: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unused: "Unused {{kind}} directive (no problems were reported).",
      unusedRule: "Unused {{kind}} directive (no problems were reported from '{{rule}}').",
      unusedEnable: "Unused {{kind}} directive (reporting is not suppressed).",
      unusedEnableRule: "Unused {{kind}} directive (reporting from '{{rule}}' is not suppressed)."
    },
    type: "problem"
  },
  create(context) {
    const reportUnusedDisableDirectives = Boolean(context.options[0]?.reportUnusedDisableDirectives);
    const directives = newCommentDirectives({
      context,
      ruleId: "svelte/comment-directive",
      reportUnusedDisableDirectives
    });
    if (!directives) {
      return {};
    }

    const { sourceCode } = context;

    function parse({ pattern, comment }) {
      const [text] = comment.value.split(DIRECTIVE_DESCRIPTION);
      const match = pattern.exec(text);
      if (match == null) {
        return null;
      }

      const commentStart = comment.range[0] + HTML_COMMENT_OPENING_LENGTH;
      const rules = [];
      for (const entry of text.slice(match[0].length).matchAll(RULE_LIST_ENTRY)) {
        const ruleId = entry[1].trim();
        const start = commentStart + match[0].length + entry.index;
        rules.push({
          ruleId,
          loc: {
            start: sourceCode.getLocFromIndex(start),
            end: sourceCode.getLocFromIndex(start + ruleId.length)
          }
        });
      }

      return {
        type: match[1],
        rules
      };
    }

    function reportUnused({ loc, messageId, data }) {
      if (reportUnusedDisableDirectives) {
        context.report({
          loc,
          messageId,
          data
        });
      }
    }

    function processBlock(comment) {
      const parsed = parse({
        pattern: COMMENT_DIRECTIVE_BLOCK,
        comment
      });
      if (parsed == null) {
        return;
      }

      const isDisable = parsed.type === DISABLE;
      const toggle = (isDisable ? directives.disableBlock : directives.enableBlock).bind(directives);
      const position = isDisable ? comment.loc.end : comment.loc.start;
      if (!parsed.rules.length) {
        reportUnused({
          loc: comment.loc,
          messageId: isDisable ? "unused" : "unusedEnable",
          data: {
            kind: parsed.type
          }
        });
        toggle({
          pos: position,
          rule: ALL_RULES,
          define: {
            loc: comment.loc.start
          }
        });
        return;
      }

      for (const rule of parsed.rules) {
        reportUnused({
          loc: rule.loc,
          messageId: isDisable ? "unusedRule" : "unusedEnableRule",
          data: {
            rule: rule.ruleId,
            kind: parsed.type
          }
        });
        toggle({
          pos: position,
          rule: rule.ruleId,
          define: {
            loc: rule.loc.start
          }
        });
      }
    }

    function processLine(comment) {
      const parsed = parse({
        pattern: COMMENT_DIRECTIVE_LINE,
        comment
      });
      const isSingleLine = comment.loc.start.line === comment.loc.end.line;
      const isSkipped = parsed == null || !isSingleLine;
      if (isSkipped) {
        return;
      }

      const line = comment.loc.start.line + (parsed.type === DISABLE_LINE ? 0 : 1);
      if (!parsed.rules.length) {
        reportUnused({
          loc: comment.loc,
          messageId: "unused",
          data: {
            kind: parsed.type
          }
        });
        directives.disableLine({
          line,
          rule: ALL_RULES,
          define: {
            loc: comment.loc.start
          }
        });
        return;
      }

      for (const rule of parsed.rules) {
        reportUnused({
          loc: rule.loc,
          messageId: "unusedRule",
          data: {
            rule: rule.ruleId,
            kind: parsed.type
          }
        });
        directives.disableLine({
          line,
          rule: rule.ruleId,
          define: {
            loc: rule.loc.start
          }
        });
      }
    }

    return {
      SvelteHTMLComment(node) {
        processBlock(node);
        processLine(node);
      },
      SvelteScriptElement(node) {
        directives.enableBlock({
          pos: node.startTag.loc.end,
          rule: ALL_RULES,
          define: {
            loc: node.loc.start
          }
        });
      }
    };
  }
};
