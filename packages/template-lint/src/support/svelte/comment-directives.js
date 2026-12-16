const COMPUTED = Symbol("computed");
const ALL = Symbol("all");
const PROCESSED_FILE = /\.svelte(?:\.js)?$/u;

function comparePos({ left, right }) {
  return left.line - right.line || left.column - right.column;
}

function locToKey(location) {
  return `line:${location.line},column${location.column}`;
}

function messageToKey(message) {
  return `line:${message.line},column${message.column - 1}`;
}

function directivesOf({ map, ruleId }) {
  return [map.get(ruleId), map.get(COMPUTED)].filter(Boolean);
}

function ruleMatcherOf(rule) {
  return typeof rule === "string" ? id => id === rule : rule;
}

/** Enable blocks that a later (in source order, earlier when walked backwards) disable block made count as used */
function usedEnableBlocks(blocks) {
  const used = new Set();
  const enables = new Set();
  for (const block of blocks.toSorted((left, right) =>
    comparePos({
      left: right.loc,
      right: left.loc
    })
  )) {
    if (block.kind === "enable") {
      if (block.targetRule === ALL) {
        enables.clear();
      }

      enables.add(block);
      continue;
    }

    for (const enable of enables) {
      const isCovered = block.targetRule === ALL || block.targetRule === enable.targetRule || enable.targetRule === ALL;
      if (isCovered) {
        used.add(enable);
        enables.delete(enable);
      }
    }
  }

  return used;
}

/**
 * eslint-plugin-svelte's comment directives: the blocks and lines a rule disables or enables, applied to the
 * finished messages the way its processor's postprocess does.
 */
export class CommentDirectives {
  constructor({ ruleId, reportUnusedDisableDirectives = false }) {
    this.lineDisableDirectives = new Map();
    this.blockDirectives = new Map();
    this.ruleId = ruleId;
    this.reportUnusedDisableDirectives = Boolean(reportUnusedDisableDirectives);
  }

  isEnabled({ message, usedDirectives }) {
    if (!message.ruleId) {
      return true;
    }

    for (const disableLines of directivesOf({
      map: this.lineDisableDirectives,
      ruleId: message.ruleId
    })) {
      const disableLine = (disableLines.get(message.line) ?? []).find(directive => directive.rule(message.ruleId));
      if (disableLine) {
        usedDirectives.add(disableLine);
        return false;
      }
    }

    const blocks = directivesOf({
      map: this.blockDirectives,
      ruleId: message.ruleId
    })
      .flat()
      .sort((left, right) =>
        comparePos({
          left: right.loc,
          right: left.loc
        })
      );
    for (const block of blocks) {
      const isApplicable =
        comparePos({
          left: message,
          right: block.loc
        }) >= 0 && block.rule(message.ruleId);
      if (!isApplicable) {
        continue;
      }

      if (block.kind === "enable") {
        return true;
      }

      usedDirectives.add(block);
      return false;
    }

    return true;
  }

  filterMessages(messages) {
    const usedDirectives = this.reportUnusedDisableDirectives
      ? usedEnableBlocks([...this.blockDirectives.values()].flat())
      : new Set();
    const filtered = messages.filter(message =>
      this.isEnabled({
        message,
        usedDirectives
      })
    );
    if (!this.reportUnusedDisableDirectives) {
      return filtered;
    }

    const usedKeys = new Set([...usedDirectives].map(directive => locToKey(directive.define.loc)));
    return filtered.filter(message => message.ruleId !== this.ruleId || !usedKeys.has(messageToKey(message)));
  }

  disableLine({ line, rule, define }) {
    const key = typeof rule === "string" ? rule : COMPUTED;
    if (!this.lineDisableDirectives.has(key)) {
      this.lineDisableDirectives.set(key, new Map());
    }

    const disableLines = this.lineDisableDirectives.get(key);
    if (!disableLines.has(line)) {
      disableLines.set(line, []);
    }

    disableLines.get(line).push({
      line,
      rule: ruleMatcherOf(rule),
      define
    });
  }

  disableBlock({ pos, rule, define }) {
    this.block({
      pos,
      rule,
      define,
      kind: "disable"
    });
  }

  enableBlock({ pos, rule, define }) {
    this.block({
      pos,
      rule,
      define,
      kind: "enable"
    });
  }

  block({ pos, rule, define, kind }) {
    const key = typeof rule === "string" ? rule : COMPUTED;
    if (!this.blockDirectives.has(key)) {
      this.blockDirectives.set(key, []);
    }

    this.blockDirectives.get(key).push({
      loc: pos,
      rule: ruleMatcherOf(rule),
      kind,
      targetRule: typeof rule === "string" ? rule : ALL,
      define
    });
  }
}

/** New directives whose filter runs on the file's finished messages; null where the Svelte processor does not run */
export function newCommentDirectives({ context, ruleId, reportUnusedDisableDirectives }) {
  if (!PROCESSED_FILE.test(context.filename)) {
    return null;
  }

  const directives = new CommentDirectives({
    ruleId,
    reportUnusedDisableDirectives
  });
  context.addMessageFilter(messages => directives.filterMessages(messages));
  return directives;
}
