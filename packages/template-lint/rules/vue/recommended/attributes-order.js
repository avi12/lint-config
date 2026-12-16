const Attrs = Object.freeze({
  DEFINITION: "DEFINITION",
  LIST_RENDERING: "LIST_RENDERING",
  CONDITIONALS: "CONDITIONALS",
  RENDER_MODIFIERS: "RENDER_MODIFIERS",
  GLOBAL: "GLOBAL",
  UNIQUE: "UNIQUE",
  SLOT: "SLOT",
  TWO_WAY_BINDING: "TWO_WAY_BINDING",
  OTHER_DIRECTIVES: "OTHER_DIRECTIVES",
  OTHER_ATTR: "OTHER_ATTR",
  ATTR_STATIC: "ATTR_STATIC",
  ATTR_DYNAMIC: "ATTR_DYNAMIC",
  ATTR_SHORTHAND_BOOL: "ATTR_SHORTHAND_BOOL",
  EVENTS: "EVENTS",
  CONTENT: "CONTENT"
});

const DIRECTIVE_TYPES = new Map([
  ["for", Attrs.LIST_RENDERING],
  ["if", Attrs.CONDITIONALS],
  ["else-if", Attrs.CONDITIONALS],
  ["else", Attrs.CONDITIONALS],
  ["show", Attrs.CONDITIONALS],
  ["cloak", Attrs.CONDITIONALS],
  ["pre", Attrs.RENDER_MODIFIERS],
  ["once", Attrs.RENDER_MODIFIERS],
  ["model", Attrs.TWO_WAY_BINDING],
  ["on", Attrs.EVENTS],
  ["html", Attrs.CONTENT],
  ["text", Attrs.CONTENT],
  ["slot", Attrs.SLOT],
  ["is", Attrs.DEFINITION]
]);

const PROP_TYPES = new Map([
  ["is", Attrs.DEFINITION],
  ["id", Attrs.GLOBAL],
  ["ref", Attrs.UNIQUE],
  ["key", Attrs.UNIQUE],
  ["slot", Attrs.SLOT],
  ["slot-scope", Attrs.SLOT]
]);

const OTHER_ATTRS = [Attrs.ATTR_DYNAMIC, Attrs.ATTR_STATIC, Attrs.ATTR_SHORTHAND_BOOL];

const DEFAULT_ORDER = [
  Attrs.DEFINITION,
  Attrs.LIST_RENDERING,
  Attrs.CONDITIONALS,
  Attrs.RENDER_MODIFIERS,
  Attrs.GLOBAL,
  [Attrs.UNIQUE, Attrs.SLOT],
  Attrs.TWO_WAY_BINDING,
  Attrs.OTHER_DIRECTIVES,
  OTHER_ATTRS,
  Attrs.EVENTS,
  Attrs.CONTENT
];

function isVBind(node) {
  return Boolean(node && node.directive && node.key.name.name === "bind");
}

function isVModel(node) {
  return Boolean(node && node.directive && node.key.name.name === "model");
}

function isVAttribute(node) {
  return Boolean(node && !node.directive);
}

function isVAttributeOrVBindOrVModel(node) {
  return isVAttribute(node) || isVBind(node) || isVModel(node);
}

function isVBindObject(node) {
  return isVBind(node) && node.key.argument == null;
}

function isVBindObjectOverrideChanged({ before, after }) {
  return before.some(
    (vBindObject, vBindObjectIndex) =>
      isVBindObject(vBindObject) &&
      before.some(
        (attribute, index) =>
          isVAttributeOrVBindOrVModel(attribute) &&
          !isVBindObject(attribute) &&
          index < vBindObjectIndex !== after.indexOf(attribute) < after.indexOf(vBindObject)
      )
  );
}

function isVShorthandBoolean(node) {
  return isVAttribute(node) && !node.value;
}

function getDirectiveKeyName({ directiveKey, sourceCode }) {
  let text = `v-${directiveKey.name.name}`;
  if (directiveKey.argument) {
    text += `:${sourceCode.getText(directiveKey.argument)}`;
  }

  for (const modifier of directiveKey.modifiers) {
    text += `.${modifier.name}`;
  }

  return text;
}

function getAttributeName({ attribute, sourceCode }) {
  if (!attribute.directive) {
    return attribute.key.name;
  }

  if (isVBind(attribute)) {
    return attribute.key.argument ? sourceCode.getText(attribute.key.argument) : "";
  }

  return getDirectiveKeyName({
    directiveKey: attribute.key,
    sourceCode
  });
}

function getAttributeType(attribute) {
  let propName = attribute.key.name;
  if (attribute.directive) {
    if (!isVBind(attribute)) {
      return DIRECTIVE_TYPES.get(attribute.key.name.name) ?? Attrs.OTHER_DIRECTIVES;
    }

    const { argument } = attribute.key;
    propName = argument && argument.type === "VIdentifier" ? argument.rawName : "";
  }

  const propType = PROP_TYPES.get(propName);
  if (propType) {
    return propType;
  }

  if (isVBind(attribute)) {
    return Attrs.ATTR_DYNAMIC;
  }

  return isVShorthandBoolean(attribute) ? Attrs.ATTR_SHORTHAND_BOOL : Attrs.ATTR_STATIC;
}

function isAlphabetical({ previousNode, currentNode, sourceCode }) {
  const previousName = getAttributeName({
    attribute: previousNode,
    sourceCode
  });
  const currentName = getAttributeName({
    attribute: currentNode,
    sourceCode
  });
  if (previousName === currentName) {
    return Number(isVBind(previousNode)) <= Number(isVBind(currentNode));
  }

  return previousName < currentName;
}

function resolveAttributeOrder(order) {
  if (!order) {
    return DEFAULT_ORDER;
  }

  const attributeOrder = [...order];
  const flatOrder = attributeOrder.flat();
  if (flatOrder.includes(Attrs.OTHER_ATTR)) {
    const clash = flatOrder.find(attribute => OTHER_ATTRS.includes(attribute));
    if (clash) {
      throw new Error(`Value "${Attrs.OTHER_ATTR}" is not allowed with "${clash}".`);
    }
  }

  for (const [index, item] of attributeOrder.entries()) {
    if (item === Attrs.OTHER_ATTR) {
      attributeOrder[index] = OTHER_ATTRS;
    } else if (Array.isArray(item) && item.includes(Attrs.OTHER_ATTR)) {
      attributeOrder[index] = [...item.filter(attribute => attribute !== Attrs.OTHER_ATTR), ...OTHER_ATTRS];
    }
  }

  return attributeOrder;
}

function positionsOf(attributeOrder) {
  const attributePosition = {};
  for (const [i, item] of attributeOrder.entries()) {
    for (const attribute of Array.isArray(item) ? item : [item]) {
      attributePosition[attribute] = i;
    }
  }

  return attributePosition;
}

function create(context) {
  const { sourceCode } = context;
  const options = context.options[0];
  const attributePosition = positionsOf(resolveAttributeOrder(options?.order));
  const shouldSortAlphabetical = Boolean(options?.alphabetical);
  const shouldSortLineLength = Boolean(options?.sortLineLength);
  const shouldIgnoreVBindObject = Boolean(options?.ignoreVBindObject);

  function moveUpPredicateOf(node) {
    if (isVBindObject(node)) {
      return isVAttributeOrVBindOrVModel;
    }

    return isVAttributeOrVBindOrVModel(node) ? isVBindObject : () => false;
  }

  function reportIssue({ node, previousNode }) {
    const { attributes } = node.parent;
    const isMoveUp = moveUpPredicateOf(node);
    const previousNodes = attributes.slice(attributes.indexOf(previousNode), attributes.indexOf(node));
    const moveNodes = [node];
    for (const previous of previousNodes) {
      if (isMoveUp(previous)) {
        moveNodes.unshift(previous);
      } else {
        moveNodes.push(previous);
      }
    }

    function fix(fixer) {
      return moveNodes.map((moveNode, index) =>
        fixer.replaceText(previousNodes[index] || node, sourceCode.getText(moveNode))
      );
    }
    const data = {
      currentNode: sourceCode.getText(node.key),
      prevNode: sourceCode.getText(previousNode.key)
    };
    const shouldSuggest = isVBindObjectOverrideChanged({
      before: [...previousNodes, node],
      after: moveNodes
    });
    context.report({
      node,
      messageId: "expectedOrder",
      data,
      fix: shouldSuggest ? null : fix,
      suggest: shouldSuggest
        ? [
            {
              messageId: "moveAttribute",
              data,
              fix
            }
          ]
        : null
    });
  }

  function getAttributeAndPositionList(node) {
    const attributes = node.attributes.filter(
      (attribute, index, all) =>
        !(shouldIgnoreVBindObject && isVBindObject(attribute)) &&
        (!isVBindObject(attribute) ||
          (!isVAttributeOrVBindOrVModel(all[index - 1]) && !isVAttributeOrVBindOrVModel(all[index + 1])))
    );
    function getPositionFromAttrIndex(index) {
      const attribute = attributes[index];
      if (isVBindObject(attribute)) {
        for (let nextIndex = index + 1; nextIndex < attributes.length; nextIndex++) {
          const next = attributes[nextIndex];
          if (isVAttributeOrVBindOrVModel(next) && !isVBindObject(next)) {
            return getPositionFromAttrIndex(nextIndex);
          }
        }
      }

      return attributePosition[getAttributeType(attribute)] ?? null;
    }
    const results = [];
    for (const [index, attr] of attributes.entries()) {
      const position = getPositionFromAttrIndex(index);
      if (position != null) {
        results.push({
          attr,
          position
        });
      }
    }

    return results;
  }

  function isInOrder({ previousNode, previousPosition, attr, position }) {
    if (previousPosition !== position) {
      return previousPosition < position;
    }

    if (shouldSortLineLength) {
      const previousLength = sourceCode.getText(previousNode).length;
      const currentLength = sourceCode.getText(attr).length;
      if (previousLength !== currentLength) {
        return previousLength < currentLength;
      }
    }

    return shouldSortAlphabetical
      ? isAlphabetical({
          previousNode,
          currentNode: attr,
          sourceCode
        })
      : true;
  }

  return sourceCode.parserServices.defineTemplateBodyVisitor({
    VStartTag(node) {
      const attributeAndPositions = getAttributeAndPositionList(node);
      if (attributeAndPositions.length <= 1) {
        return;
      }

      let { attr: previousNode, position: previousPosition } = attributeAndPositions[0];
      for (const { attr, position } of attributeAndPositions.slice(1)) {
        if (
          isInOrder({
            previousNode,
            previousPosition,
            attr,
            position
          })
        ) {
          previousNode = attr;
          previousPosition = position;
        } else {
          reportIssue({
            node: attr,
            previousNode
          });
        }
      }
    }
  });
}

/** eslint-plugin-vue's `vue/attributes-order` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce order of attributes",
      categories: ["vue3-recommended", "vue2-recommended"],
      url: "https://eslint.vuejs.org/rules/attributes-order.html"
    },
    fixable: "code",
    hasSuggestions: true,
    schema: [
      {
        type: "object",
        properties: {
          order: {
            type: "array",
            items: {
              oneOf: [
                {
                  enum: Object.values(Attrs)
                },
                {
                  type: "array",
                  items: {
                    enum: Object.values(Attrs),
                    uniqueItems: true,
                    additionalItems: false
                  }
                }
              ]
            },
            uniqueItems: true,
            additionalItems: false
          },
          alphabetical: {
            type: "boolean"
          },
          sortLineLength: {
            type: "boolean"
          },
          ignoreVBindObject: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      expectedOrder: 'Attribute "{{currentNode}}" should go before "{{prevNode}}".',
      moveAttribute: 'Move "{{currentNode}}" before "{{prevNode}}", which changes what `v-bind="..."` overrides.'
    }
  },
  create
};
