import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";

/** Every directive of an element or start tag with the given name */
export function getDirectives({ node, name }) {
  const startTag = node.type === "VElement" ? node.startTag : node;
  return startTag.attributes.filter(attribute => attribute.directive && attribute.key.name.name === name);
}

function isQuote(character) {
  return character === '"' || character === "'";
}

function hasNoRawValue(node) {
  return node.value == null || node.value.expression != null;
}

/** Whether a directive's value is empty (`=""`) */
export function isEmptyValueDirective({ node, context }) {
  if (hasNoRawValue(node)) {
    return false;
  }

  let valueText = context.sourceCode.getText(node.value);
  const isQuoted = isQuote(valueText[0]) && valueText[0] === valueText.at(-1);
  if (isQuoted) {
    valueText = valueText.slice(1, -1);
  }

  return !valueText;
}

/** Whether a directive's value holds no expression (`=" "`, a lone comment) */
export function isEmptyExpressionValueDirective({ node, context }) {
  if (hasNoRawValue(node)) {
    return false;
  }

  const valueNode = node.value;
  const tokenStore = context.sourceCode.parserServices.getTemplateBodyTokenStore();
  let openingQuote = null;
  let closingQuote = null;
  for (const token of tokenStore.getTokens(node)) {
    if (token.range[1] <= valueNode.range[0]) {
      continue;
    }

    if (valueNode.range[1] <= token.range[0]) {
      return true;
    }

    const isPunctuatorQuote = token.type === "Punctuator" && isQuote(token.value);
    if (!openingQuote && isPunctuatorQuote) {
      openingQuote = token;
      continue;
    }

    const isClosingQuote =
      !closingQuote && openingQuote && token.type === "Punctuator" && token.value === openingQuote.value;
    if (isClosingQuote) {
      closingQuote = token;
      continue;
    }

    return false;
  }

  return true;
}

function previousSiblingElement(node) {
  let previousElement = null;
  const siblings = node.parent?.children ?? [];
  for (const sibling of siblings) {
    if (sibling === node) {
      return previousElement;
    }

    if (sibling.type === "VElement") {
      previousElement = sibling;
    }
  }

  return null;
}

/** Whether the previous sibling element carries `v-if` or `v-else-if` */
export function prevElementHasIf(node) {
  const previous = previousSiblingElement(node);
  return (
    previous != null &&
    previous.startTag.attributes.some(
      attribute => attribute.directive && (attribute.key.name.name === "if" || attribute.key.name.name === "else-if")
    )
  );
}

/**
 * Every chain of child elements connected by `v-if` / `v-else-if` / `v-else`
 *
 * @yields {object[]} one chain of sibling elements
 */
export function* iterateChildElementsChains(node) {
  let isVIf = false;
  let elementChain = [];
  for (const childNode of node.children) {
    if (childNode.type !== "VElement") {
      const isBlankText = childNode.type === "VText" && childNode.value.trim() === "";
      if (!isBlankText) {
        isVIf = false;
      }

      continue;
    }

    let isConnected = false;
    if (
      hasDirective({
        node: childNode,
        name: "if"
      })
    ) {
      isVIf = true;
    } else if (
      hasDirective({
        node: childNode,
        name: "else-if"
      })
    ) {
      isConnected = isVIf;
      isVIf = true;
    } else if (
      hasDirective({
        node: childNode,
        name: "else"
      })
    ) {
      isConnected = isVIf;
      isVIf = false;
    } else {
      isVIf = false;
    }

    if (isConnected) {
      elementChain.push(childNode);
      continue;
    }

    if (elementChain.length > 0) {
      yield elementChain;
    }

    elementChain = [childNode];
  }

  if (elementChain.length > 0) {
    yield elementChain;
  }
}

/** Whether two nodes are made of the same tokens */
export function equalTokens({ left, right, tokenStore }) {
  const leftTokens = tokenStore.getTokens(left);
  const rightTokens = tokenStore.getTokens(right);
  return (
    leftTokens.length === rightTokens.length &&
    leftTokens.every((token, i) => token.type === rightTokens[i].type && token.value === rightTokens[i].value)
  );
}

export { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";
