import { parseFile } from "./parse.js";
import { interpolate, locationOf, resolveFix } from "./report.js";
import { createSourceCode } from "./source-code.js";
import { assignParents, createEmitter } from "./traverse.js";

const MAX_FIX_PASSES = 10;

function createContext({ id, rule, options, sourceCode, filename, cwd, messages, messageFilters }) {
  return {
    id,
    options,
    settings: {},
    filename,
    physicalFilename: filename,
    cwd,
    sourceCode,
    parserServices: sourceCode.parserServices,
    languageOptions: {
      parserOptions: {}
    },
    getSourceCode: () => sourceCode,
    getFilename: () => filename,
    getPhysicalFilename: () => filename,
    getCwd: () => cwd,
    addMessageFilter: filter => messageFilters.push(filter),
    report(descriptor) {
      const template = descriptor.messageId ? rule.meta?.messages?.[descriptor.messageId] : descriptor.message;
      if (template === undefined) {
        throw new Error(`${id} reported an unknown messageId ${descriptor.messageId}`);
      }

      const loc = locationOf(descriptor);
      messages.push({
        ruleId: id,
        message: interpolate({
          message: template,
          data: descriptor.data
        }),
        line: loc.start.line,
        column: loc.start.column + 1,
        endLine: loc.end.line,
        endColumn: loc.end.column + 1,
        fix: resolveFix({
          fix: descriptor.fix,
          text: sourceCode.text
        })
      });
    }
  };
}

function wrapListener({ id, listener }) {
  return node => {
    try {
      listener(node);
    } catch (error) {
      throw new Error(`${id} threw on ${node.type}: ${error.message}`, { cause: error });
    }
  };
}

/** One lint pass over `text`: every rule's findings, sorted by position */
function lintOnce({ text, filename, cwd, rules }) {
  const parsed = parseFile({
    text,
    filename
  });
  const visitorKeys = parsed.visitorKeys ?? {};
  const sourceCode = createSourceCode({
    text,
    ast: parsed.ast,
    parserServices: parsed.services,
    scopeManager: parsed.scopeManager,
    visitorKeys
  });
  assignParents({
    root: parsed.ast,
    visitorKeys
  });

  const messages = [];
  const messageFilters = [];
  const emitter = createEmitter();
  for (const { id, rule, options } of rules) {
    const context = createContext({
      id,
      rule,
      options,
      sourceCode,
      filename,
      cwd,
      messages,
      messageFilters
    });
    const visitor = rule.create(context) ?? {};
    for (const [key, listener] of Object.entries(visitor)) {
      if (typeof listener === "function") {
        emitter.add({
          key,
          listener: wrapListener({
            id,
            listener
          })
        });
      }
    }
  }

  emitter.traverse({
    root: parsed.ast,
    visitorKeys
  });
  let sorted = messages.sort((left, right) => left.line - right.line || left.column - right.column);
  for (const filter of messageFilters) {
    sorted = filter(sorted);
  }

  return sorted;
}

/** Applies the non-overlapping fixes in source order; returns null when none applied */
function applyFixes({ text, messages }) {
  const edits = messages
    .map(message => message.fix)
    .filter(Boolean)
    .sort((left, right) => left.range[0] - right.range[0]);
  let output = "";
  let cursor = 0;
  let applied = 0;
  for (const edit of edits) {
    const isOverlapping = edit.range[0] < cursor;
    if (isOverlapping) {
      continue;
    }

    output += text.slice(cursor, edit.range[0]) + edit.text;
    cursor = edit.range[1];
    applied++;
  }

  return applied ? output + text.slice(cursor) : null;
}

/**
 * Lints one file's text. With `isFix`, applies fixes and lints again until nothing more can be fixed (at most ten
 * passes, as ESLint does); `output` is the fixed text, or null when nothing changed.
 */
export function lintText({ text, filename, cwd = process.cwd(), rules, isFix = false }) {
  let current = text;
  let messages = lintOnce({
    text: current,
    filename,
    cwd,
    rules
  });
  for (let pass = 0; isFix && pass < MAX_FIX_PASSES; pass++) {
    const fixed = applyFixes({
      text: current,
      messages
    });
    if (fixed === null) {
      break;
    }

    current = fixed;
    messages = lintOnce({
      text: current,
      filename,
      cwd,
      rules
    });
  }

  return {
    messages,
    output: current === text ? null : current
  };
}
