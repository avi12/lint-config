import nthCheck from "nth-check";
import selectorParser from "postcss-selector-parser";

import { getAttribute, isVElement } from "#template-lint/src/support/vue/ast/ast.js";

class SelectorError extends Error {}

const WHITESPACE = /\s+/gu;

function getAttributeValue({ element, attribute }) {
  const node = getAttribute({
    node: element,
    name: attribute
  });
  return node ? node.value?.value || "" : null;
}

function getBeforeElements(element) {
  const { parent } = element;
  const index = parent.children.indexOf(element);
  return parent.children.slice(0, index).filter(isVElement);
}

function getAfterElements(element) {
  const { parent } = element;
  const index = parent.children.indexOf(element);
  return parent.children.slice(index + 1).filter(isVElement);
}

function isDescendantCombinator(node) {
  return Boolean(node && node.type === "combinator" && !node.value.trim());
}

function cleanSelectorChildren(selector) {
  const nodes = [];
  let last = null;
  for (const node of selector.nodes) {
    if (node.type === "root") {
      throw new SelectorError("Unexpected state type=root");
    }

    const isLeadingDescendant = (last == null || last.type === "combinator") && isDescendantCombinator(node);
    if (node.type === "comment" || isLeadingDescendant) {
      continue;
    }

    const isRedundantDescendant = isDescendantCombinator(last) && node.type === "combinator";
    if (isRedundantDescendant) {
      nodes.pop();
    }

    nodes.push(node);
    last = node;
  }

  if (isDescendantCombinator(last)) {
    nodes.pop();
  }

  return nodes;
}

function compound({ first, second }) {
  return (element, subject) => first(element, subject) && second(element, subject);
}

function combination({ left, combinator, right }) {
  switch (combinator.trim()) {
    case "":
      return (element, subject) => {
        if (!right(element, null)) {
          return false;
        }

        for (let { parent } = element; parent.type === "VElement"; parent = parent.parent) {
          if (left(parent, subject)) {
            return true;
          }
        }

        return false;
      };
    case ">":
      return (element, subject) =>
        right(element, null) && element.parent.type === "VElement" && left(element.parent, subject);
    case "+":
      return (element, subject) => {
        if (!right(element, null)) {
          return false;
        }

        const before = getBeforeElements(element).pop() || null;
        return before ? left(before, subject) : false;
      };
    case "~":
      return (element, subject) =>
        right(element, null) && getBeforeElements(element).some(before => left(before, subject));
    default:
      throw new SelectorError(`Unknown combinator: ${combinator}.`);
  }
}

function attributeMatcher(selector) {
  const key = selector.attribute;
  if (!selector.operator) {
    return element =>
      getAttributeValue({
        element,
        attribute: key
      }) != null;
  }

  const value = selector.value || "";
  function buildMatcher(test) {
    const expected = selector.insensitive ? value.toLowerCase() : value;
    return element => {
      const attributeValue = getAttributeValue({
        element,
        attribute: key
      });
      if (attributeValue == null) {
        return false;
      }

      return test(selector.insensitive ? attributeValue.toLowerCase() : attributeValue, expected);
    };
  }
  switch (selector.operator) {
    case "=":
      return buildMatcher((actual, expected) => actual === expected);
    case "~=":
      return buildMatcher((actual, expected) => actual.split(WHITESPACE).includes(expected));
    case "|=":
      return buildMatcher((actual, expected) => actual === expected || actual.startsWith(`${expected}-`));
    case "^=":
      return buildMatcher((actual, expected) => actual.startsWith(expected));
    case "$=":
      return buildMatcher((actual, expected) => actual.endsWith(expected));
    case "*=":
      return buildMatcher((actual, expected) => actual.includes(expected));
    default:
      throw new SelectorError(`Unsupported operator: ${selector.operator}.`);
  }
}

function parseNth(pseudoNode) {
  const argumentsText = pseudoNode.toString().slice(pseudoNode.value.length).toLowerCase();
  const openParenIndex = argumentsText.indexOf("(");
  const closeParenIndex = argumentsText.lastIndexOf(")");
  const isUnparenthesized = openParenIndex === -1 || closeParenIndex === -1;
  if (isUnparenthesized) {
    throw new SelectorError(`Cannot parse An+B micro syntax (:nth-xxx() argument): ${argumentsText}.`);
  }

  const argument = argumentsText.slice(openParenIndex + 1, closeParenIndex).trim();
  try {
    return nthCheck(argument);
  } catch {
    throw new SelectorError(`Cannot parse An+B micro syntax (:nth-xxx() argument): '${argument}'.`);
  }
}

function nthMatcher(testIndex) {
  return element => {
    const elements = element.parent.children.filter(isVElement);
    return testIndex(elements.indexOf(element), elements.length);
  };
}

function nthOfTypeMatcher(testIndex) {
  return element => {
    const elements = element.parent.children.filter(child => isVElement(child) && child.rawName === element.rawName);
    return testIndex(elements.indexOf(element), elements.length);
  };
}

function descendantMatcher({ selectors, getStartElements }) {
  return element => {
    const elements = [...getStartElements(element)];
    for (let current = elements.shift(); current; current = elements.shift()) {
      if (selectors(current, element)) {
        return true;
      }

      elements.push(...current.children.filter(isVElement));
    }

    return false;
  };
}

function hasMatcher(selectorNodes) {
  const selectors = selectorNodes.map(selector => {
    const nodes = cleanSelectorChildren(selector);
    const [firstNode] = nodes;
    const isSiblingStart = firstNode.type === "combinator" && (firstNode.value === "+" || firstNode.value === "~");
    return descendantMatcher({
      selectors: selectorToMatcher(nodes),
      getStartElements: isSiblingStart ? getAfterElements : element => element.children.filter(isVElement)
    });
  });
  return (element, subject) => selectors.some(selector => selector(element, subject));
}

function pseudoMatcher(selector) {
  const pseudo = selector.value;
  switch (pseudo) {
    case ":not": {
      const selectors = selectorsToMatcher(selector.nodes);
      return (element, subject) => !selectors(element, subject);
    }
    case ":is":
    case ":where":
      return selectorsToMatcher(selector.nodes);
    case ":has":
      return hasMatcher(selector.nodes);
    case ":empty":
      return element => element.children.every(child => child.type === "VText" && !child.value.trim());
    case ":nth-child":
      return nthMatcher(parseNth(selector));
    case ":nth-last-child": {
      const nth = parseNth(selector);
      return nthMatcher((index, length) => nth(length - index - 1));
    }
    case ":first-child":
      return nthMatcher(index => index === 0);
    case ":last-child":
      return nthMatcher((index, length) => index === length - 1);
    case ":only-child":
      return nthMatcher((index, length) => index === 0 && length === 1);
    case ":nth-of-type":
      return nthOfTypeMatcher(parseNth(selector));
    case ":nth-last-of-type": {
      const nth = parseNth(selector);
      return nthOfTypeMatcher((index, length) => nth(length - index - 1));
    }
    case ":first-of-type":
      return nthOfTypeMatcher(index => index === 0);
    case ":last-of-type":
      return nthOfTypeMatcher((index, length) => index === length - 1);
    case ":only-of-type":
      return nthOfTypeMatcher((index, length) => index === 0 && length === 1);
    default:
      throw new SelectorError(`Unsupported pseudo selector: ${pseudo}.`);
  }
}

function nodeToMatcher(selector) {
  switch (selector.type) {
    case "attribute":
      return attributeMatcher(selector);
    case "class":
      return element =>
        Boolean(
          getAttributeValue({
            element,
            attribute: "class"
          })
            ?.split(WHITESPACE)
            .includes(selector.value)
        );
    case "id":
      return element =>
        getAttributeValue({
          element,
          attribute: "id"
        }) === selector.value;
    case "tag":
      return element => element.rawName === selector.value;
    case "universal":
      return () => true;
    case "pseudo":
      return pseudoMatcher(selector);
    case "nesting":
      throw new SelectorError("Unsupported nesting selector.");
    default:
      throw new SelectorError(`Unknown selector: ${selector.value}.`);
  }
}

function selectorToMatcher(selectorChildren) {
  const nodes = [...selectorChildren];
  let result = null;
  for (let node = nodes.shift(); node; node = nodes.shift()) {
    if (node.type !== "combinator") {
      const matcher = nodeToMatcher(node);
      result = result
        ? compound({
            first: result,
            second: matcher
          })
        : matcher;
      continue;
    }

    const combinator = node.value;
    const next = nodes.shift();
    if (!next) {
      throw new SelectorError(`Expected selector after '${combinator}'.`);
    }

    if (next.type === "combinator") {
      throw new SelectorError(`Unexpected combinator '${next.value}'.`);
    }

    result = combination({
      left: result || ((element, subject) => element === subject),
      combinator,
      right: nodeToMatcher(next)
    });
  }

  if (!result) {
    throw new SelectorError("Unexpected empty selector.");
  }

  return result;
}

function selectorsToMatcher(selectorNodes) {
  const selectors = selectorNodes.map(node => selectorToMatcher(cleanSelectorChildren(node)));
  return (element, subject) => selectors.some(selector => selector(element, subject));
}

const NEVER_MATCHES = { test: () => false };

function reportAtOrigin({ context, message }) {
  context.report({
    loc: {
      line: 0,
      column: 0
    },
    message
  });
}

/** A CSS selector compiled into a `VElement` matcher; a bad selector is reported and never matches */
export function parseSelector({ selector, context }) {
  let astSelector = null;
  try {
    astSelector = selectorParser().astSync(selector);
  } catch {
    reportAtOrigin({
      context,
      message: `Cannot parse selector: ${selector}.`
    });
    return NEVER_MATCHES;
  }

  try {
    const test = selectorsToMatcher(astSelector.nodes);
    return {
      test: element => test(element, null)
    };
  } catch (error) {
    if (!(error instanceof SelectorError)) {
      throw error;
    }

    reportAtOrigin({
      context,
      message: error.message
    });
    return NEVER_MATCHES;
  }
}
