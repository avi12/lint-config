import { getAttribute, getDirective, isInRange } from "#template-lint/src/support/vue/ast/ast.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";
import {
  equalTokens,
  iterateChildElementsChains
} from "#template-lint/src/support/vue/template/template-attributes.js";

function isIterationVariableOf({ variable, element }) {
  const { startTag } = element;
  return (
    variable?.kind === "v-for" && variable.id.range[0] > startTag.range[0] && variable.id.range[1] < startTag.range[1]
  );
}

function getUsingIterationVars({ expression, element }) {
  if (expression?.type !== "VExpressionContainer") {
    return [];
  }

  return expression.references
    .map(({ variable }) => variable)
    .filter(variable =>
      isIterationVariableOf({
        variable,
        element
      })
    );
}

function getSlotVForVariables({ slot, vFor }) {
  const expression = vFor?.value?.expression;
  const isBoundSlotInLoop = Boolean(slot?.directive) && Boolean(expression);
  if (!isBoundSlotInLoop) {
    return null;
  }

  const variables = getUsingIterationVars({
    expression: slot.value,
    element: slot.parent.parent
  });
  return variables.length > 0
    ? {
        expression,
        variables
      }
    : null;
}

function getNormalizedName({ slotAttribute, sourceCode }) {
  if (!slotAttribute) {
    return "default";
  }

  if (!slotAttribute.directive) {
    return slotAttribute.value ? slotAttribute.value.value : "default";
  }

  return slotAttribute.value ? `[${sourceCode.getText(slotAttribute.value)}]` : "[null]";
}

function getSlotContext({ element, sourceCode }) {
  const slot =
    getAttribute({
      node: element,
      name: "slot"
    }) ||
    getDirective({
      node: element,
      name: "bind",
      argument: "slot"
    });
  const vFor = getDirective({
    node: element,
    name: "for"
  });
  return {
    element,
    slot,
    vFor,
    slotVForVars: getSlotVForVariables({
      slot,
      vFor
    }),
    normalizedName: getNormalizedName({
      slotAttribute: slot,
      sourceCode
    })
  };
}

function areSlotVForVariablesEqual({ left, right, tokenStore }) {
  function isEqual({ leftNode, rightNode }) {
    return (
      leftNode.type === rightNode.type &&
      equalTokens({
        left: leftNode,
        right: rightNode,
        tokenStore
      })
    );
  }

  const isSameShape =
    left.variables.length === right.variables.length &&
    isEqual({
      leftNode: left.expression.right,
      rightNode: right.expression.right
    });
  if (!isSameShape) {
    return false;
  }

  const checkedNames = new Set();
  const length = Math.min(left.expression.left.length, right.expression.left.length);
  for (let index = 0; index < length; index++) {
    const leftPattern = left.expression.left[index];
    const rightPattern = right.expression.left[index];
    const leftVariable = left.variables.find(variable =>
      isInRange({
        rangeOrNode: leftPattern,
        target: variable.id
      })
    );
    const rightVariable = right.variables.find(variable =>
      isInRange({
        rangeOrNode: rightPattern,
        target: variable.id
      })
    );
    const isBoth = Boolean(leftVariable) && Boolean(rightVariable);
    if (!isBoth) {
      const isOne = Boolean(leftVariable) || Boolean(rightVariable);
      if (isOne) {
        return false;
      }

      continue;
    }

    const isDifferent =
      leftVariable.id.name !== rightVariable.id.name ||
      !isEqual({
        leftNode: leftPattern,
        rightNode: rightPattern
      });
    if (isDifferent) {
      return false;
    }

    checkedNames.add(leftVariable.id.name);
  }

  return left.variables.every(
    variable => checkedNames.has(variable.id.name) || right.variables.some(other => variable.id.name === other.id.name)
  );
}

function isSameSlot({ targetSlot, slot, tokenStore }) {
  const isBothStatic = !targetSlot.slotVForVars && !slot.slotVForVars;
  if (isBothStatic) {
    return targetSlot.normalizedName === slot.normalizedName;
  }

  const isBothIterated = Boolean(targetSlot.slotVForVars) && Boolean(slot.slotVForVars);
  return (
    isBothIterated &&
    areSlotVForVariablesEqual({
      left: targetSlot.slotVForVars,
      right: slot.slotVForVars,
      tokenStore
    })
  );
}

function hasSameSlotDirective({ ownerElement, targetSlot, sourceCode, tokenStore }) {
  for (const group of iterateChildElementsChains(ownerElement)) {
    if (group.includes(targetSlot.element)) {
      continue;
    }

    const hasSame = group.some(childElement =>
      isSameSlot({
        targetSlot,
        slot: getSlotContext({
          element: childElement,
          sourceCode
        }),
        tokenStore
      })
    );
    if (hasSame) {
      return true;
    }
  }

  return false;
}

/** Whether an element's `slot` / `slot-scope` can be rewritten to `v-slot` */
export function canConvertToVSlot({ element, sourceCode, tokenStore }) {
  const ownerElement = element.parent;
  const isComponentChild =
    ownerElement.type !== "VDocumentFragment" &&
    isCustomComponent({
      node: ownerElement
    }) &&
    ownerElement.name !== "component";
  if (!isComponentChild) {
    return false;
  }

  const slot = getSlotContext({
    element,
    sourceCode
  });
  const isLoopWithoutSlotVariables = Boolean(slot.vFor) && !slot.slotVForVars;
  return (
    !isLoopWithoutSlotVariables &&
    !hasSameSlotDirective({
      ownerElement,
      targetSlot: slot,
      sourceCode,
      tokenStore
    })
  );
}
