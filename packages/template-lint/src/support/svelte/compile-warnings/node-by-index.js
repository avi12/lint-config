import { childKeysOf } from "#template-lint/src/engine/traverse.js";

function isNode(value) {
  return typeof value?.type === "string" && Array.isArray(value.range);
}

function containingChildOf({ node, index, visitorKeys }) {
  for (const key of childKeysOf({
    node,
    visitorKeys
  })) {
    const value = node[key];
    const candidates = Array.isArray(value) ? value : [value];
    const child = candidates.find(
      candidate => isNode(candidate) && candidate.range[0] <= index && index < candidate.range[1]
    );
    if (child) {
      return child;
    }
  }

  return null;
}

/** ESLint's `SourceCode#getNodeByRangeIndex`: the deepest node whose range holds `index` */
export function getNodeByRangeIndex({ sourceCode, index }) {
  const { ast, visitorKeys } = sourceCode;
  if (!(ast.range[0] <= index && index < ast.range[1])) {
    return null;
  }

  let result = ast;
  for (
    let child = containingChildOf({
      node: ast,
      index,
      visitorKeys
    });
    child;
    child = containingChildOf({
      node: child,
      index,
      visitorKeys
    })
  ) {
    result = child;
  }

  return result;
}
