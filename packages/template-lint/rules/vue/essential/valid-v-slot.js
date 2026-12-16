import { getDirective, isDef, isInRange } from "#template-lint/src/support/vue/ast/ast.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";
import {
  equalTokens,
  getDirectives,
  isEmptyExpressionValueDirective,
  isEmptyValueDirective,
  iterateChildElementsChains
} from "#template-lint/src/support/vue/template/template-attributes.js";

function getSlotDirectivesOnChildren(node) {
  const groups = [];
  for (const group of iterateChildElementsChains(node)) {
    const slotDirectives = group
      .map(childElement =>
        childElement.name === "template"
          ? getDirective({
              node: childElement,
              name: "slot"
            })
          : null
      )
      .filter(isDef);
    if (slotDirectives.length > 0) {
      groups.push(slotDirectives);
    }
  }

  return groups;
}

function getNormalizedName({ node, sourceCode }) {
  if (node.key.argument == null) {
    return "default";
  }

  return node.key.modifiers.length === 0
    ? sourceCode.getText(node.key.argument)
    : sourceCode.text.slice(node.key.argument.range[0], node.key.range[1]);
}

function getUsingIterationVars({ argument, element }) {
  if (argument?.type !== "VExpressionContainer") {
    return [];
  }

  const variables = [];
  for (const { variable } of argument.references) {
    const isInStartTag =
      variable != null &&
      variable.kind === "v-for" &&
      variable.id.range[0] > element.startTag.range[0] &&
      variable.id.range[1] < element.startTag.range[1];
    if (isInStartTag) {
      variables.push(variable);
    }
  }

  return variables;
}

function getVSlotVForVariableIfUsingIterationVars({ vSlot, vFor }) {
  const expression = vFor?.value?.expression;
  if (!expression) {
    return null;
  }

  const variables = getUsingIterationVars({
    argument: vSlot.key.argument,
    element: vSlot.parent.parent
  });
  return variables.length > 0
    ? {
        expr: expression,
        variables
      }
    : null;
}

function areVSlotVForVariablesEqual({ first, second, tokenStore }) {
  function isEqual({ left, right }) {
    return (
      left.type === right.type &&
      equalTokens({
        left,
        right,
        tokenStore
      })
    );
  }

  const isSameShape =
    first.variables.length === second.variables.length &&
    isEqual({
      left: first.expr.right,
      right: second.expr.right
    });
  if (!isSameShape) {
    return false;
  }

  const checkedVariableNames = new Set();
  const length = Math.min(first.expr.left.length, second.expr.left.length);
  for (let index = 0; index < length; index++) {
    const firstPattern = first.expr.left[index];
    const secondPattern = second.expr.left[index];
    const firstVariable = first.variables.find(variable =>
      isInRange({
        rangeOrNode: firstPattern,
        target: variable.id
      })
    );
    const secondVariable = second.variables.find(variable =>
      isInRange({
        rangeOrNode: secondPattern,
        target: variable.id
      })
    );
    if (firstVariable && secondVariable) {
      const isSameVariable =
        firstVariable.id.name === secondVariable.id.name &&
        isEqual({
          left: firstPattern,
          right: secondPattern
        });
      if (!isSameVariable) {
        return false;
      }

      checkedVariableNames.add(firstVariable.id.name);
    } else if (firstVariable || secondVariable) {
      return false;
    }
  }

  return first.variables.every(
    variable =>
      checkedVariableNames.has(variable.id.name) || second.variables.some(other => variable.id.name === other.id.name)
  );
}

function filterSameSlot({ vSlotGroups, currentVSlot, currentVSlotVForVars, sourceCode, tokenStore }) {
  const currentName = getNormalizedName({
    node: currentVSlot,
    sourceCode
  });
  function isSameSlot(vSlot) {
    if (
      getNormalizedName({
        node: vSlot,
        sourceCode
      }) !== currentName
    ) {
      return false;
    }

    const vForExpression = getVSlotVForVariableIfUsingIterationVars({
      vSlot,
      vFor: getDirective({
        node: vSlot.parent.parent,
        name: "for"
      })
    });
    if (currentVSlotVForVars && vForExpression) {
      return areVSlotVForVariablesEqual({
        first: currentVSlotVForVars,
        second: vForExpression,
        tokenStore
      });
    }

    return !currentVSlotVForVars && !vForExpression;
  }
  return vSlotGroups.map(vSlots => vSlots.filter(isSameSlot)).filter(slots => slots.length > 0);
}

function isUsingScopeVar(vSlot) {
  const { argument } = vSlot.key;
  const { value } = vSlot;
  if (!argument || !value || argument.type !== "VExpressionContainer") {
    return false;
  }

  return argument.references.some(
    ({ variable }) =>
      variable != null &&
      variable.kind === "scope" &&
      variable.id.range[0] > value.range[0] &&
      variable.id.range[1] < value.range[1]
  );
}

function hasInvalidModifiers({ vSlot, shouldAllowModifiers }) {
  return shouldAllowModifiers
    ? vSlot.key.argument == null && vSlot.key.modifiers.length > 0
    : vSlot.key.modifiers.length > 0;
}

/** eslint-plugin-vue's `vue/valid-v-slot` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-slot` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-slot.html"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          allowModifiers: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      ownerMustBeCustomElement: "'v-slot' directive must be owned by a custom element, but '{{name}}' is not.",
      namedSlotMustBeOnTemplate: "Named slots must use '<template>' on a custom element.",
      defaultSlotMustBeOnTemplate:
        "Default slot must use '<template>' on a custom element when there are other named slots.",
      disallowDuplicateSlotsOnElement: "An element cannot have multiple 'v-slot' directives.",
      disallowDuplicateSlotsOnChildren:
        "An element cannot have multiple '<template>' elements which are distributed to the same slot.",
      disallowArgumentUseSlotParams: "Dynamic argument of 'v-slot' directive cannot use that slot parameter.",
      disallowAnyModifier: "'v-slot' directive doesn't support any modifier.",
      requireAttributeValue: "'v-slot' directive on a custom element requires that attribute value."
    }
  },
  create(context) {
    const { sourceCode } = context;
    const tokenStore = sourceCode.parserServices.getTemplateBodyTokenStore?.();
    const shouldAllowModifiers = (context.options[0] || {}).allowModifiers === true;
    function checkDuplicatesOnChildren({ node, element, vSlotGroupsOnChildren }) {
      const vFor = getDirective({
        node: element,
        name: "for"
      });
      const vSlotVForVar = getVSlotVForVariableIfUsingIterationVars({
        vSlot: node,
        vFor
      });
      const vSlotGroupsOfSameSlot = filterSameSlot({
        vSlotGroups: vSlotGroupsOnChildren,
        currentVSlot: node,
        currentVSlotVForVars: vSlotVForVar,
        sourceCode,
        tokenStore
      });
      const isLaterDuplicate = vSlotGroupsOfSameSlot.length >= 2 && !vSlotGroupsOfSameSlot[0].includes(node);
      if (isLaterDuplicate) {
        context.report({
          node,
          messageId: "disallowDuplicateSlotsOnChildren"
        });
      }

      const isIteratedWithoutVariable = vFor && !vSlotVForVar;
      if (isIteratedWithoutVariable) {
        context.report({
          node,
          messageId: "disallowDuplicateSlotsOnChildren"
        });
      }
    }
    function isMissingDefaultValue(node) {
      return (
        !node.value ||
        isEmptyValueDirective({
          node,
          context
        }) ||
        isEmptyExpressionValueDirective({
          node,
          context
        })
      );
    }
    return sourceCode.parserServices.defineTemplateBodyVisitor({
      "VAttribute[directive=true][key.name.name='slot']"(node) {
        const { argument } = node.key;
        const isDefaultSlot = argument == null || (argument.type === "VIdentifier" && argument.name === "default");
        const element = node.parent.parent;
        const parentElement = element.parent;
        const ownerElement = element.name === "template" ? parentElement : element;
        if (ownerElement.type === "VDocumentFragment") {
          return;
        }

        const vSlotsOnElement = getDirectives({
          node: element,
          name: "slot"
        });
        const vSlotGroupsOnChildren = getSlotDirectivesOnChildren(ownerElement);
        if (!isCustomComponent({ node: ownerElement })) {
          context.report({
            node,
            messageId: "ownerMustBeCustomElement",
            data: {
              name: ownerElement.rawName
            }
          });
        }

        const isNamedOutsideTemplate = !isDefaultSlot && element.name !== "template";
        if (isNamedOutsideTemplate) {
          context.report({
            node,
            messageId: "namedSlotMustBeOnTemplate"
          });
        }

        const isOwnedByElement = ownerElement === element;
        const isDefaultBesideNamed = isOwnedByElement && vSlotGroupsOnChildren.length > 0;
        if (isDefaultBesideNamed) {
          context.report({
            node,
            messageId: "defaultSlotMustBeOnTemplate"
          });
        }

        const isExtraSlotOnElement = vSlotsOnElement.length >= 2 && vSlotsOnElement[0] !== node;
        if (isExtraSlotOnElement) {
          context.report({
            node,
            messageId: "disallowDuplicateSlotsOnElement"
          });
        }

        if (ownerElement === parentElement) {
          checkDuplicatesOnChildren({
            node,
            element,
            vSlotGroupsOnChildren
          });
        }

        if (isUsingScopeVar(node)) {
          context.report({
            node,
            messageId: "disallowArgumentUseSlotParams"
          });
        }

        const lastModifier = node.key.modifiers.at(-1);
        const hasDisallowedModifier =
          lastModifier &&
          hasInvalidModifiers({
            vSlot: node,
            shouldAllowModifiers
          });
        if (hasDisallowedModifier) {
          context.report({
            node,
            loc: {
              start: node.key.modifiers[0].loc.start,
              end: lastModifier.loc.end
            },
            messageId: "disallowAnyModifier"
          });
        }

        const isMissingRequiredValue = isOwnedByElement && isDefaultSlot && isMissingDefaultValue(node);
        if (isMissingRequiredValue) {
          context.report({
            node,
            messageId: "requireAttributeValue"
          });
        }
      }
    });
  }
};
