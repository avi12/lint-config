import { AST } from "vue-eslint-parser";

import { hasAttribute, hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import {
  HTML_ELEMENT_NAMES,
  MATH_ELEMENT_NAMES,
  SVG_ELEMENT_NAMES,
  VUE_BUILTIN_ELEMENT_NAMES
} from "#template-lint/src/support/vue/data/element-names.js";

const { NS } = AST;

/** Whether an element is in the HTML namespace */
export function isHtmlElementNode(node) {
  return node.namespace === NS.HTML;
}

/** Whether an element is in the SVG namespace */
export function isSvgElementNode(node) {
  return node.namespace === NS.SVG;
}

/** Whether an element is in the MathML namespace */
export function isMathElementNode(node) {
  return node.namespace === NS.MathML;
}

/** Whether a name is a well-known HTML element */
export function isHtmlWellKnownElementName(name) {
  return HTML_ELEMENT_NAMES.has(name);
}

/** Whether a name is a well-known SVG element */
export function isSvgWellKnownElementName(name) {
  return SVG_ELEMENT_NAMES.has(name);
}

/** Whether a name is a well-known MathML element */
export function isMathWellKnownElementName(name) {
  return MATH_ELEMENT_NAMES.has(name);
}

/** Whether a name is one of Vue's built-in elements */
export function isVueBuiltInElementName(name) {
  return VUE_BUILTIN_ELEMENT_NAMES.has(name.toLowerCase());
}

/** Whether an element is a component rather than a known HTML, SVG or MathML element */
export function isCustomComponent({ node, shouldIgnoreElementNamespaces = false }) {
  const hasIs =
    hasAttribute({
      node,
      name: "is"
    }) ||
    hasDirective({
      node,
      name: "bind",
      argument: "is"
    }) ||
    hasDirective({
      node,
      name: "is"
    });
  if (hasIs) {
    return true;
  }

  const isHtmlName = isHtmlWellKnownElementName(node.rawName);
  const isSvgName = isSvgWellKnownElementName(node.rawName);
  const isMathName = isMathWellKnownElementName(node.rawName);
  if (shouldIgnoreElementNamespaces) {
    return !isHtmlName && !isSvgName && !isMathName;
  }

  return (
    (isHtmlElementNode(node) && !isHtmlName) ||
    (isSvgElementNode(node) && !isSvgName) ||
    (isMathElementNode(node) && !isMathName)
  );
}
