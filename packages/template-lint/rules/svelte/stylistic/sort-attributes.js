import { getAttributeKeyText } from "#template-lint/src/support/svelte/ast-utils.js";
import { toRegExp } from "#template-lint/src/support/svelte/regexp.js";

const DEFAULT_ORDER = [
  "this",
  "bind:this",
  "id",
  "name",
  "slot",
  {
    match: "/^--/u",
    sort: "alphabetical"
  },
  ["style", "/^style:/u"],
  "class",
  {
    match: "/^class:/u",
    sort: "alphabetical"
  },
  {
    match: ["!/:/u", "!/^(?:this|id|name|style|class)$/u", "!/^--/u"],
    sort: "alphabetical"
  },
  ["/^bind:/u", "!bind:this", "/^on:/u"],
  {
    match: "/^use:/u",
    sort: "alphabetical"
  },
  {
    match: "/^transition:/u",
    sort: "alphabetical"
  },
  {
    match: "/^in:/u",
    sort: "alphabetical"
  },
  {
    match: "/^out:/u",
    sort: "alphabetical"
  },
  {
    match: "/^animate:/u",
    sort: "alphabetical"
  },
  {
    match: "/^let:/u",
    sort: "alphabetical"
  }
];
const NEGATION = "!";
const SORT_IGNORE = "ignore";
const SORT_ALPHABETICAL = "alphabetical";

function compileMatcher(patterns) {
  const rules = patterns.map(pattern => {
    const isNegative = pattern.startsWith(NEGATION);
    const regex = toRegExp(isNegative ? pattern.slice(1) : pattern);
    return {
      isNegative,
      match: text => regex.test(text)
    };
  });
  return text => {
    let result = Boolean(rules[0]?.isNegative);
    for (const { isNegative, match } of rules) {
      const shouldFlip = result !== !isNegative && match(text);
      if (shouldFlip) {
        result = !isNegative;
      }
    }

    return result;
  };
}

function compileUncached(option) {
  if (typeof option === "string" || Array.isArray(option)) {
    return {
      match: compileMatcher([option].flat()),
      sort: SORT_IGNORE
    };
  }

  return {
    match: compileUncached(option.match).match,
    sort: option.sort || SORT_IGNORE
  };
}

function compileOption(option) {
  const cache = new Map();
  const compiled = compileUncached(option);
  return {
    match(text) {
      if (!cache.has(text)) {
        cache.set(text, compiled.match(text));
      }

      return cache.get(text);
    },
    sort: compiled.sort
  };
}

function parseOption(option) {
  const compiled = (option?.order ?? DEFAULT_ORDER).map(compileOption);
  return {
    ignore: key => !compiled.some(entry => entry.match(key)),
    compare(left, right) {
      for (const entry of compiled) {
        const isLeftMatch = entry.match(left);
        const isRightMatch = entry.match(right);
        if (isLeftMatch && isRightMatch) {
          const isTie = entry.sort !== SORT_ALPHABETICAL || left === right;
          if (isTie) {
            return 0;
          }

          return left < right ? -1 : 1;
        }

        if (isLeftMatch) {
          return -1;
        }

        if (isRightMatch) {
          return 1;
        }
      }

      throw new Error("Illegal state");
    }
  };
}

function attributesBetween({ node, previousNode }) {
  const { attributes } = node.parent;
  return attributes.slice(attributes.indexOf(previousNode), attributes.indexOf(node));
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [
      {
        type: "object",
        properties: {
          order: {
            type: "array",
            items: {
              anyOf: [
                { type: "string" },
                {
                  type: "array",
                  items: {
                    type: "string"
                  },
                  uniqueItems: true,
                  minItems: 1
                },
                {
                  type: "object",
                  properties: {
                    match: {
                      anyOf: [
                        { type: "string" },
                        {
                          type: "array",
                          items: {
                            type: "string"
                          },
                          uniqueItems: true,
                          minItems: 1
                        }
                      ]
                    },
                    sort: {
                      enum: ["alphabetical", "ignore"]
                    }
                  },
                  required: ["match", "sort"],
                  additionalProperties: false
                }
              ]
            },
            uniqueItems: true,
            additionalItems: false
          },
          alphabetical: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      shouldBefore: "Attribute '{{currentKey}}' should go before '{{prevKey}}'."
    },
    type: "layout",
    fixable: "code"
  },
  create(context) {
    const option = parseOption(context.options[0]);
    const keyTexts = new Map();

    function getKeyText(node) {
      if (!keyTexts.has(node)) {
        keyTexts.set(
          node,
          getAttributeKeyText({
            node,
            context
          })
        );
      }

      return keyTexts.get(node);
    }

    function report({ node, previousNode }) {
      context.report({
        node,
        messageId: "shouldBefore",
        data: {
          currentKey: getKeyText(node),
          prevKey: getKeyText(previousNode)
        },
        fix(fixer) {
          const previousNodes = attributesBetween({
            node,
            previousNode
          });
          return [node, ...previousNodes].map((moveNode, i) =>
            fixer.replaceText(previousNodes[i] || node, context.sourceCode.getText(moveNode))
          );
        }
      });
    }

    function verifyForSpreadAttributeExist(node) {
      const { attributes } = node.parent;
      const previousNodes = [];
      for (const previousNode of attributes.slice(0, attributes.indexOf(node)).toReversed()) {
        if (previousNode.type === "SvelteSpreadAttribute") {
          break;
        }

        previousNodes.unshift(previousNode);
      }

      const key = getKeyText(node);
      const invalidPreviousNode = previousNodes.find(previousNode => {
        const previousKey = getKeyText(previousNode);
        return !option.ignore(previousKey) && option.compare(previousKey, key) > 0;
      });
      if (invalidPreviousNode) {
        report({
          node,
          previousNode: invalidPreviousNode
        });
      }
    }

    return {
      SvelteStartTag(node) {
        const validPreviousNodes = [];
        for (const attribute of node.attributes) {
          if (attribute.type === "SvelteSpreadAttribute") {
            continue;
          }

          const key = getKeyText(attribute);
          if (option.ignore(key)) {
            continue;
          }

          const invalidPreviousNode = validPreviousNodes.find(
            previousNode => option.compare(getKeyText(previousNode), key) > 0
          );
          if (!invalidPreviousNode) {
            validPreviousNodes.push(attribute);
            continue;
          }

          const hasSpreadBetween = attributesBetween({
            node: attribute,
            previousNode: invalidPreviousNode
          }).some(between => between.type === "SvelteSpreadAttribute");
          if (hasSpreadBetween) {
            verifyForSpreadAttributeExist(attribute);
          } else {
            report({
              node: attribute,
              previousNode: invalidPreviousNode
            });
          }
        }
      }
    };
  }
};
