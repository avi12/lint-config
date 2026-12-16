import { createTokenStore } from "./token-store.js";

const LINE_BREAK = /\r\n|[\r\n\u2028\u2029]/gu;
const SPACE_BETWEEN = /\s/u;

function lineStartsOf(text) {
  const starts = [0];
  for (const match of text.matchAll(LINE_BREAK)) {
    starts.push(match.index + match[0].length);
  }

  return starts;
}

function scopeOf({ scopeManager, node }) {
  for (let current = node; current; current = current.parent) {
    const scope = scopeManager.acquire(current, true);
    if (!scope) {
      continue;
    }

    const isFunctionName = scope.type === "function-expression-name";
    return isFunctionName ? scope.childScopes[0] : scope;
  }

  return scopeManager.globalScope;
}

/**
 * ESLint's `SourceCode` for one parsed file: text, lines, location math, tokens and comments, scopes, and the
 * parser's services, so rules written against ESLint's rule API run unchanged.
 */
export function createSourceCode({ text, ast, parserServices, scopeManager, visitorKeys }) {
  const lineStarts = lineStartsOf(text);
  const tokenStore = createTokenStore({
    tokens: ast.tokens ?? [],
    comments: ast.comments ?? []
  });

  function getLocFromIndex(index) {
    let low = 0;
    let high = lineStarts.length - 1;
    while (low < high) {
      const middle = (low + high + 1) >>> 1;
      if (lineStarts[middle] <= index) {
        low = middle;
      } else {
        high = middle - 1;
      }
    }

    return {
      line: low + 1,
      column: index - lineStarts[low]
    };
  }

  function getIndexFromLoc({ line, column }) {
    return (lineStarts[line - 1] ?? text.length) + column;
  }

  function getScope(node) {
    return scopeOf({
      scopeManager,
      node
    });
  }

  return {
    ...tokenStore,
    text,
    ast,
    hasBOM: false,
    lines: text.split(LINE_BREAK),
    lineStartIndices: lineStarts,
    parserServices: parserServices ?? {},
    scopeManager,
    visitorKeys,
    getText(node, beforeCount = 0, afterCount = 0) {
      if (!node) {
        return text;
      }

      return text.slice(Math.max(0, node.range[0] - beforeCount), node.range[1] + afterCount);
    },
    getLines() {
      return this.lines;
    },
    getAllComments() {
      return ast.comments ?? [];
    },
    getLocFromIndex,
    getIndexFromLoc,
    getScope,
    getDeclaredVariables(node) {
      return scopeManager?.getDeclaredVariables(node) ?? [];
    },
    getAncestors(node) {
      const ancestors = [];
      for (let current = node.parent; current; current = current.parent) {
        ancestors.unshift(current);
      }

      return ancestors;
    },
    isSpaceBetween(left, right) {
      const [start, end] =
        left.range[1] <= right.range[0] ? [left.range[1], right.range[0]] : [right.range[1], left.range[0]];
      return SPACE_BETWEEN.test(text.slice(start, end));
    },
    markVariableAsUsed(name, refNode = ast) {
      for (let scope = getScope(refNode); scope; scope = scope.upper) {
        const variable = scope.set?.get(name);
        if (variable) {
          variable.eslintUsed = true;
          return true;
        }
      }

      return false;
    }
  };
}
