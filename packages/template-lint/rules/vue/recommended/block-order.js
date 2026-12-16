import { hasInvalidEOF, isVElement } from "#template-lint/src/support/vue/ast/ast.js";
import { parseSelector } from "#template-lint/src/support/vue/template/selector.js";

const DEFAULT_ORDER = Object.freeze([["script", "template"], "style"]);

function getAttributeString(element) {
  return element.startTag.attributes
    .map(attribute => {
      if (attribute.value && attribute.value.type !== "VLiteral") {
        return "";
      }

      const valueSuffix = attribute.value?.value ? `=${attribute.value.value}` : "";
      return `${attribute.key.name}${valueSuffix}`;
    })
    .join(" ");
}

function withLeadingSpace(text) {
  return text ? ` ${text}` : "";
}

/** eslint-plugin-vue's `vue/block-order` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce order of component top-level elements",
      categories: ["vue3-recommended", "vue2-recommended"],
      url: "https://eslint.vuejs.org/rules/block-order.html"
    },
    fixable: "code",
    schema: [
      {
        type: "object",
        properties: {
          order: {
            type: "array",
            items: {
              oneOf: [
                {
                  type: "string"
                },
                {
                  type: "array",
                  items: {
                    type: "string"
                  },
                  uniqueItems: true
                }
              ]
            },
            uniqueItems: true
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unexpected:
        "'<{{elementName}}{{elementAttributes}}>' should be above '<{{firstUnorderedName}}{{firstUnorderedAttributes}}>' on line {{line}}."
    }
  },
  create(context) {
    const orders = [];
    const orderOptions = context.options[0]?.order || DEFAULT_ORDER;
    for (const [index, selectorOrSelectors] of orderOptions.entries()) {
      const selectors = Array.isArray(selectorOrSelectors) ? selectorOrSelectors : [selectorOrSelectors];
      for (const selector of selectors) {
        orders.push({
          selectorText: selector,
          selector: parseSelector({
            selector,
            context
          }),
          index
        });
      }
    }

    const { sourceCode } = context;
    const documentFragment = sourceCode.parserServices.getDocumentFragment?.();
    function getTopLevelHTMLElements() {
      return documentFragment ? documentFragment.children.filter(isVElement) : [];
    }
    return {
      Program(node) {
        if (hasInvalidEOF(node)) {
          return;
        }

        const elements = getTopLevelHTMLElements();
        const elementsWithOrder = elements.flatMap(element => {
          const order = orders.find(candidate => candidate.selector.test(element));
          return order
            ? {
                order,
                element
              }
            : [];
        });
        for (const [index, { order: expected, element }] of elementsWithOrder.entries()) {
          const [firstUnordered] = elementsWithOrder
            .slice(0, index)
            .filter(({ order }) => expected.index < order.index)
            .toSorted((first, second) => first.order.index - second.order.index);
          if (!firstUnordered) {
            continue;
          }

          context.report({
            node: element,
            loc: element.loc,
            messageId: "unexpected",
            data: {
              elementName: element.name,
              elementAttributes: withLeadingSpace(getAttributeString(element)),
              firstUnorderedName: firstUnordered.element.name,
              firstUnorderedAttributes: withLeadingSpace(getAttributeString(firstUnordered.element)),
              line: firstUnordered.element.loc.start.line
            },
            *fix(fixer) {
              const fixedElements = elements.flatMap(candidate => {
                if (candidate === firstUnordered.element) {
                  return [element, candidate];
                }

                return candidate === element ? [] : [candidate];
              });
              for (let i = elements.length - 1; i >= 0; i--) {
                if (elements[i] !== fixedElements[i]) {
                  yield fixer.replaceTextRange(elements[i].range, sourceCode.text.slice(...fixedElements[i].range));
                }
              }
            }
          });
        }
      }
    };
  }
};
