/** The element just before an element among its parent's children, or null */
export function prevSibling(node) {
  let previousElement = null;
  for (const sibling of node.parent?.children ?? []) {
    if (sibling === node) {
      return previousElement;
    }

    if (sibling.type === "VElement") {
      previousElement = sibling;
    }
  }

  return null;
}

/** Whether a template node is anything but whitespace-only text */
export function isNotEmptyTextNode(node) {
  return !(node.type === "VText" && node.value.trim() === "");
}
