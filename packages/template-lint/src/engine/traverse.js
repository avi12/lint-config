import esquery from "esquery";

const EXIT_SUFFIX = ":exit";
const PLAIN_TYPE = /^[A-Za-z]+$/u;
const SKIPPED_KEYS = new Set(["parent", "leadingComments", "trailingComments", "loc", "range", "tokens", "comments"]);

function isNode(value) {
  return value !== null && typeof value === "object" && typeof value.type === "string";
}

/** The child keys of `node`: the parser's visitor keys, or every key holding nodes when the parser has none */
export function childKeysOf({ node, visitorKeys }) {
  return (
    visitorKeys[node.type] ??
    Object.keys(node).filter(key => {
      if (SKIPPED_KEYS.has(key)) {
        return false;
      }

      const value = node[key];
      return Array.isArray(value) ? value.some(isNode) : isNode(value);
    })
  );
}

function* childrenOf({ node, visitorKeys }) {
  for (const key of childKeysOf({
    node,
    visitorKeys
  })) {
    const value = node[key];
    const candidates = Array.isArray(value) ? value : [value];
    yield* candidates.filter(isNode);
  }
}

/** Points every node below `root` at its parent, as ESLint does before any rule runs */
export function assignParents({ root, visitorKeys }) {
  const stack = [root];
  while (stack.length) {
    const node = stack.pop();
    for (const child of childrenOf({
      node,
      visitorKeys
    })) {
      child.parent = node;
      stack.push(child);
    }
  }
}

/** Depth first: enter listeners on the way down, `:exit` listeners on the way up */
function walk({ node, ancestry, emit, visitorKeys }) {
  emit({
    node,
    ancestry,
    isExit: false,
    visitorKeys
  });
  ancestry.unshift(node);
  for (const child of childrenOf({
    node,
    visitorKeys
  })) {
    walk({
      node: child,
      ancestry,
      emit,
      visitorKeys
    });
  }

  ancestry.shift();
  emit({
    node,
    ancestry,
    isExit: true,
    visitorKeys
  });
}

/**
 * The listeners of every rule, keyed for dispatch: plain node types go in a map, anything else is an esquery
 * selector matched per node.
 */
export function createEmitter() {
  const byType = new Map();
  const bySelector = [];

  function add({ key, listener }) {
    const isExit = key.endsWith(EXIT_SUFFIX);
    const selector = isExit ? key.slice(0, -EXIT_SUFFIX.length) : key;
    if (PLAIN_TYPE.test(selector)) {
      const typeKey = isExit ? `${selector}${EXIT_SUFFIX}` : selector;
      byType.set(typeKey, [...(byType.get(typeKey) ?? []), listener]);
      return;
    }

    bySelector.push({
      parsed: esquery.parse(selector),
      isExit,
      listener
    });
  }

  function emit({ node, ancestry, isExit, visitorKeys }) {
    const typeKey = isExit ? `${node.type}${EXIT_SUFFIX}` : node.type;
    for (const listener of byType.get(typeKey) ?? []) {
      listener(node);
    }

    for (const entry of bySelector) {
      const isMatch =
        entry.isExit === isExit &&
        esquery.matches(node, entry.parsed, ancestry, {
          visitorKeys,
          fallback: candidate =>
            childKeysOf({
              node: candidate,
              visitorKeys
            })
        });
      if (isMatch) {
        entry.listener(node);
      }
    }
  }

  return {
    add,
    isEmpty: () => !byType.size && !bySelector.length,
    /** Walks `root` depth first, calling enter listeners on the way down and `:exit` listeners on the way up */
    traverse({ root, visitorKeys }) {
      walk({
        node: root,
        ancestry: [],
        emit,
        visitorKeys
      });
    }
  };
}
