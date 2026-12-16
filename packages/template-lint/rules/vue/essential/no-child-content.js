import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isNotEmptyTextNode } from "#template-lint/src/support/vue/template/template-nodes.js";

const Order = Object.freeze({
  LESS: "less",
  GREATER: "greater",
  EQUAL: "equal"
});

function comparePositions({ left, right }) {
  const isLess = left.line < right.line || (left.line === right.line && left.column < right.column);
  if (isLess) {
    return Order.LESS;
  }

  const isGreater = left.line > right.line || (left.line === right.line && left.column > right.column);
  return isGreater ? Order.GREATER : Order.EQUAL;
}

function getLocationRange(nodes) {
  let start;
  let end;
  for (const node of nodes) {
    const isEarlier =
      !start ||
      comparePositions({
        left: node.loc.start,
        right: start
      }) === Order.LESS;
    if (isEarlier) {
      start = node.loc.start;
    }

    const isLater =
      !end ||
      comparePositions({
        left: node.loc.end,
        right: end
      }) === Order.GREATER;
    if (isLater) {
      end = node.loc.end;
    }
  }

  return start === undefined || end === undefined
    ? undefined
    : {
        start,
        end
      };
}

/** eslint-plugin-vue's `vue/no-child-content` */
export default {
  meta: {
    type: "problem",
    docs: {
      description:
        "disallow element's child contents which would be overwritten by a directive like `v-html` or `v-text`"
    },
    fixable: null,
    hasSuggestions: true,
    schema: [
      {
        type: "object",
        additionalProperties: false,
        properties: {
          additionalDirectives: {
            type: "array",
            uniqueItems: true,
            minItems: 1,
            items: {
              type: "string"
            }
          }
        },
        required: ["additionalDirectives"]
      }
    ],
    messages: {
      disallowedChildContent:
        "Child content is disallowed because it will be overwritten by the v-{{ directiveName }} directive.",
      removeChildContent: "Remove child content."
    }
  },
  create(context) {
    const directives = new Set(["html", "text", ...(context.options[0]?.additionalDirectives ?? [])]);
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true]"(directiveNode) {
          const directiveName = directiveNode.key.name.name;
          const elementNode = directiveNode.parent.parent;
          const isSkipped = elementNode.endTag === null || !directives.has(directiveName);
          if (isSkipped) {
            return;
          }

          const elementComments = context.sourceCode.parserServices
            .getTemplateBodyTokenStore()
            .getTokensBetween(elementNode.startTag, elementNode.endTag, {
              includeComments: true,
              filter: token => token.type === "HTMLComment"
            });
          const childNodes = [...elementNode.children, ...elementComments];
          if (!childNodes.some(childNode => isNotEmptyTextNode(childNode))) {
            return;
          }

          context.report({
            node: elementNode,
            loc: getLocationRange(childNodes),
            messageId: "disallowedChildContent",
            data: {
              directiveName
            },
            suggest: [
              {
                messageId: "removeChildContent",
                *fix(fixer) {
                  for (const childNode of childNodes) {
                    yield fixer.remove(childNode);
                  }
                }
              }
            ]
          });
        }
      }
    });
  }
};
