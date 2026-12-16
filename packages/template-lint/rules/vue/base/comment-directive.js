import { isVElement } from "#template-lint/src/support/vue/ast/ast.js";

const RULE_ID = "vue/comment-directive";
const COMMENT_DIRECTIVE_BLOCK = /^\s*(eslint-(?:en|dis)able)(?:\s+|$)/u;
const COMMENT_DIRECTIVE_LINE = /^\s*(eslint-disable(?:-next)?-line)(?:\s+|$)/u;
const DIRECTIVE_DESCRIPTION = /\s-{2,}\s/u;
const RULE_NAME = /([^\s,]+)[\s,]*/gu;
const COMMENT_OPENER_LENGTH = 4;

function parse({ pattern, comment }) {
  const [text] = comment.split(DIRECTIVE_DESCRIPTION, 1);
  const match = pattern.exec(text);
  if (match === null) {
    return null;
  }

  const rules = [];
  let startIndex = match[0].length;
  const rulesPattern = new RegExp(RULE_NAME.source, "gu");
  rulesPattern.lastIndex = startIndex;
  for (let found = rulesPattern.exec(text); found; found = rulesPattern.exec(text)) {
    rules.push({
      ruleId: found[1].trim(),
      index: startIndex
    });
    startIndex = rulesPattern.lastIndex;
  }

  return {
    type: match[1],
    rules
  };
}

function enable({ context, loc, group, rule }) {
  if (rule) {
    context.report({
      loc,
      messageId: group === "block" ? "enableBlockRule" : "enableLineRule",
      data: {
        rule
      }
    });
    return;
  }

  context.report({
    loc,
    messageId: group === "block" ? "enableBlock" : "enableLine"
  });
}

function disable({ context, loc, group, rule, key }) {
  if (rule) {
    context.report({
      loc,
      messageId: group === "block" ? "disableBlockRule" : "disableLineRule",
      data: {
        rule,
        key
      }
    });
    return;
  }

  context.report({
    loc,
    messageId: group === "block" ? "disableBlock" : "disableLine",
    data: {
      key
    }
  });
}

function locToKey(location) {
  return `line:${location.line},column${location.column}`;
}

function reportUnused({ context, comment, kind }) {
  context.report({
    loc: comment.loc,
    messageId: "unused",
    data: {
      kind
    }
  });
  return locToKey(comment.loc.start);
}

function reportUnusedRules({ context, comment, kind, rules }) {
  const { sourceCode } = context;
  const commentStart = comment.range[0] + COMMENT_OPENER_LENGTH;
  return rules.map(rule => {
    const start = sourceCode.getLocFromIndex(commentStart + rule.index);
    const end = sourceCode.getLocFromIndex(commentStart + rule.index + rule.ruleId.length);
    context.report({
      loc: {
        start,
        end
      },
      messageId: "unusedRule",
      data: {
        rule: rule.ruleId,
        kind
      }
    });
    return {
      ruleId: rule.ruleId,
      key: locToKey(start)
    };
  });
}

function rulesToDisable({ context, comment, parsed, shouldReportUnused }) {
  return shouldReportUnused
    ? reportUnusedRules({
        context,
        comment,
        kind: parsed.type,
        rules: parsed.rules
      })
    : parsed.rules;
}

function keyToDisable({ context, comment, parsed, shouldReportUnused }) {
  return shouldReportUnused
    ? reportUnused({
        context,
        comment,
        kind: parsed.type
      })
    : "";
}

function processBlock({ context, comment, shouldReportUnused }) {
  const parsed = parse({
    pattern: COMMENT_DIRECTIVE_BLOCK,
    comment: comment.value
  });
  if (parsed === null) {
    return;
  }

  const loc = comment.loc.start;
  const group = "block";
  const directive = {
    context,
    comment,
    parsed,
    shouldReportUnused
  };
  if (parsed.type !== "eslint-disable") {
    const rules = parsed.rules.length > 0 ? parsed.rules.map(rule => rule.ruleId) : [null];
    for (const rule of rules) {
      enable({
        context,
        loc,
        group,
        rule
      });
    }

    return;
  }

  if (parsed.rules.length === 0) {
    disable({
      context,
      loc,
      group,
      rule: null,
      key: keyToDisable(directive)
    });
    return;
  }

  for (const rule of rulesToDisable(directive)) {
    disable({
      context,
      loc,
      group,
      rule: rule.ruleId,
      key: rule.key || "*"
    });
  }
}

function processLine({ context, comment, shouldReportUnused }) {
  const parsed = parse({
    pattern: COMMENT_DIRECTIVE_LINE,
    comment: comment.value
  });
  const isSingleLineDirective = parsed !== null && comment.loc.start.line === comment.loc.end.line;
  if (!isSingleLineDirective) {
    return;
  }

  const line = comment.loc.start.line + (parsed.type === "eslint-disable-line" ? 0 : 1);
  const column = -1;
  const group = "line";
  const directive = {
    context,
    comment,
    parsed,
    shouldReportUnused
  };
  const targets =
    parsed.rules.length > 0
      ? rulesToDisable(directive)
      : [
          {
            ruleId: null,
            key: keyToDisable(directive)
          }
        ];
  for (const target of targets) {
    disable({
      context,
      loc: {
        line,
        column
      },
      group,
      rule: target.ruleId,
      key: target.key || ""
    });
    enable({
      context,
      loc: {
        line: line + 1,
        column
      },
      group,
      rule: target.ruleId
    });
  }
}

function extractTopLevelDocumentFragmentComments(documentFragment) {
  const elements = documentFragment.children.filter(isVElement);
  return documentFragment.comments.filter(comment =>
    elements.every(element => comment.range[1] <= element.range[0] || element.range[1] <= comment.range[0])
  );
}

function addDisableRule({ disableRuleKeys, rule, key }) {
  const keys = disableRuleKeys.get(rule) ?? [];
  keys.push(key);
  disableRuleKeys.set(rule, keys);
}

function createState() {
  return {
    disableAllKeys: new Set(),
    disableRuleKeys: new Map()
  };
}

function applyDirective({ state, message }) {
  const [kind, first, second] = message.message.split(" ");
  const group = kind.endsWith("block") ? state.block : state.line;
  switch (kind) {
    case "--block":
    case "--line": {
      group.disableAllKeys.add(first);
      break;
    }

    case "++block":
    case "++line": {
      group.disableAllKeys.clear();
      break;
    }

    case "-block":
    case "-line": {
      addDisableRule({
        disableRuleKeys: group.disableRuleKeys,
        rule: first,
        key: second
      });
      break;
    }

    case "+block":
    case "+line": {
      group.disableRuleKeys.delete(first);
      break;
    }

    default: {
      for (const each of [state.block, state.line]) {
        each.disableAllKeys.clear();
        each.disableRuleKeys.clear();
      }
    }
  }
}

function suppressionKeysOf({ state, message }) {
  const keys = [...state.block.disableAllKeys, ...state.line.disableAllKeys];
  if (message.ruleId) {
    keys.push(...(state.block.disableRuleKeys.get(message.ruleId) ?? []));
    keys.push(...(state.line.disableRuleKeys.get(message.ruleId) ?? []));
  }

  return keys;
}

function isUnusedReport(message) {
  return message.message.startsWith("Unused ");
}

function keyOfMessage(message) {
  return locToKey({
    line: message.line,
    column: message.column - 1
  });
}

/** eslint-plugin-vue's processor: applies the directives and drops the findings they cover */
function postprocess(messages) {
  const state = {
    block: createState(),
    line: createState()
  };
  const usedKeys = [];
  const unusedReports = new Map();
  const kept = messages.filter(message => {
    if (message.ruleId === RULE_ID) {
      if (isUnusedReport(message)) {
        unusedReports.set(keyOfMessage(message), message);
      } else {
        applyDirective({
          state,
          message
        });
      }

      return false;
    }

    const keys = suppressionKeysOf({
      state,
      message
    });
    usedKeys.push(...keys);
    return keys.length === 0;
  });
  if (unusedReports.size === 0) {
    return kept;
  }

  for (const key of usedKeys) {
    unusedReports.delete(key);
  }

  kept.push(...unusedReports.values());
  return kept.sort((left, right) => left.line - right.line || left.column - right.column);
}

/**
 * eslint-plugin-vue's `vue/comment-directive`: disable-directive comments in the template. Its reports are
 * directives that `postprocess` consumes to drop the findings they cover. It does
 * not honour `noInlineConfig`, exactly as with ESLint.
 */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "support comment-directives in `<template>`",
      categories: ["base"]
    },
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
      disableBlock: "--block {{key}}",
      enableBlock: "++block",
      disableLine: "--line {{key}}",
      enableLine: "++line",
      disableBlockRule: "-block {{rule}} {{key}}",
      enableBlockRule: "+block {{rule}}",
      disableLineRule: "-line {{rule}} {{key}}",
      enableLineRule: "+line {{rule}}",
      clear: "clear",
      unused: "Unused {{kind}} directive (no problems were reported).",
      unusedRule: "Unused {{kind}} directive (no problems were reported from '{{rule}}')."
    }
  },
  create(context) {
    const shouldReportUnused = (context.options[0] || {}).reportUnusedDisableDirectives;
    context.addMessageFilter(postprocess);
    const documentFragment = context.sourceCode.parserServices.getDocumentFragment?.();
    function processComments(comments) {
      for (const comment of comments) {
        const directive = {
          context,
          comment,
          shouldReportUnused
        };
        processBlock(directive);
        processLine(directive);
      }
    }

    return {
      Program(node) {
        if (node.templateBody) {
          processComments(node.templateBody.comments);
          context.report({
            loc: node.templateBody.loc.end,
            messageId: "clear"
          });
        }

        if (!documentFragment) {
          return;
        }

        processComments(extractTopLevelDocumentFragmentComments(documentFragment));
        for (const element of documentFragment.children.filter(isVElement)) {
          context.report({
            loc: element.loc.end,
            messageId: "clear"
          });
        }
      }
    };
  }
};
