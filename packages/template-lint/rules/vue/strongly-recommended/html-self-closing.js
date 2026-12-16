import { hasInvalidEOF } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { VOID_ELEMENT_NAMES } from "#template-lint/src/support/vue/data/element-names.js";
import {
  isCustomComponent,
  isHtmlElementNode,
  isMathElementNode,
  isSvgElementNode,
  isVueBuiltInElementName
} from "#template-lint/src/support/vue/template/elements.js";

const ELEMENT_TYPE_MESSAGES = Object.freeze({
  NORMAL: "HTML elements",
  VOID: "HTML void elements",
  COMPONENT: "Vue.js custom components",
  SVG: "SVG elements",
  MATH: "MathML elements",
  UNKNOWN: "unknown elements"
});
const OPTION_VALUE = {
  $ref: "#/definitions/optionValue"
};
const SELF_CLOSING_SUFFIX_LENGTH = "/>".length;

function parseOptions(options) {
  return {
    NORMAL: options?.html?.normal || "always",
    VOID: options?.html?.void || "never",
    COMPONENT: options?.html?.component || "always",
    SVG: options?.svg || "always",
    MATH: options?.math || "always",
    UNKNOWN: null
  };
}

function getElementType(node) {
  if (
    isCustomComponent({
      node
    }) ||
    isVueBuiltInElementName(node.rawName)
  ) {
    return "COMPONENT";
  }

  if (isHtmlElementNode(node)) {
    return VOID_ELEMENT_NAMES.has(node.name) ? "VOID" : "NORMAL";
  }

  if (isSvgElementNode(node)) {
    return "SVG";
  }

  return isMathElementNode(node) ? "MATH" : "UNKNOWN";
}

function isEmpty({ node, sourceCode }) {
  const start = node.startTag.range[1];
  const end = node.endTag ? node.endTag.range[0] : node.range[1];
  return sourceCode.text.slice(start, end).trim() === "";
}

/** eslint-plugin-vue's `vue/html-self-closing` */
export default {
  meta: {
    type: "layout",
    docs: {
      description: "enforce self-closing style",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/html-self-closing.html"
    },
    fixable: "code",
    schema: {
      definitions: {
        optionValue: {
          enum: ["always", "never", "any"]
        }
      },
      type: "array",
      items: [
        {
          type: "object",
          properties: {
            html: {
              type: "object",
              properties: {
                normal: OPTION_VALUE,
                void: OPTION_VALUE,
                component: OPTION_VALUE
              },
              additionalProperties: false
            },
            svg: OPTION_VALUE,
            math: OPTION_VALUE
          },
          additionalProperties: false
        }
      ],
      maxItems: 1
    },
    messages: {
      requireSelfClosing: "Require self-closing on {{elementType}} (<{{name}}>).",
      disallowSelfClosing: "Disallow self-closing on {{elementType}} (<{{name}}/>)."
    }
  },
  create(context) {
    const { sourceCode } = context;
    const options = parseOptions(context.options[0]);
    let isInvalidEOF = false;
    function lastStartTagToken(node) {
      return sourceCode.parserServices.getTemplateBodyTokenStore().getLastToken(node.startTag);
    }

    function reportRequired({ node, elementType }) {
      context.report({
        node: node.endTag || node,
        messageId: "requireSelfClosing",
        data: {
          elementType: ELEMENT_TYPE_MESSAGES[elementType],
          name: node.rawName
        },
        fix(fixer) {
          const close = lastStartTagToken(node);
          if (close.type !== "HTMLTagClose") {
            return null;
          }

          const hasSpaceBefore = /\s/u.test(sourceCode.text[close.range[0] - 1]);
          return fixer.replaceTextRange([close.range[0], node.range[1]], hasSpaceBefore ? "/>" : " />");
        }
      });
    }

    function reportDisallowed({ node, elementType }) {
      context.report({
        node,
        loc: {
          start: {
            line: node.loc.end.line,
            column: node.loc.end.column - SELF_CLOSING_SUFFIX_LENGTH
          },
          end: node.loc.end
        },
        messageId: "disallowSelfClosing",
        data: {
          elementType: ELEMENT_TYPE_MESSAGES[elementType],
          name: node.rawName
        },
        fix(fixer) {
          const close = lastStartTagToken(node);
          if (close.type !== "HTMLSelfClosingTagClose") {
            return null;
          }

          if (elementType === "VOID") {
            return fixer.replaceText(close, ">");
          }

          const elementPart = sourceCode.text.slice(node.range[0], close.range[0]);
          return fixer.replaceText(node, `${elementPart}></${node.rawName}>`);
        }
      });
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          if (isInvalidEOF || node.parent.type === "VDocumentFragment") {
            return;
          }

          const elementType = getElementType(node);
          const mode = options[elementType];
          if (
            mode === "always" &&
            !node.startTag.selfClosing &&
            isEmpty({
              node,
              sourceCode
            })
          ) {
            reportRequired({
              node,
              elementType
            });
          }

          if (mode === "never" && node.startTag.selfClosing) {
            reportDisallowed({
              node,
              elementType
            });
          }
        }
      },
      scriptVisitor: {
        Program(node) {
          isInvalidEOF = hasInvalidEOF(node);
        }
      }
    });
  }
};
