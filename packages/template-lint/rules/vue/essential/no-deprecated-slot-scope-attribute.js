import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { canConvertToVSlot } from "#template-lint/src/support/vue/template/v-slot-conversion.js";

function isSlotAttribute(attribute) {
  return attribute.directive === false && attribute.key.name === "slot";
}

function isBoundSlotAttribute(attribute) {
  const { key } = attribute;
  return (
    attribute.directive === true &&
    key.name.name === "bind" &&
    key.argument?.type === "VIdentifier" &&
    key.argument.name === "slot"
  );
}

/** eslint-plugin-vue's `vue/no-deprecated-slot-scope-attribute` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow deprecated `slot-scope` attribute (in Vue.js 2.6.0+)"
    },
    fixable: "code",
    schema: [],
    messages: {
      forbiddenSlotScopeAttribute: "`slot-scope` are deprecated."
    }
  },
  create(context) {
    const { sourceCode } = context;
    const tokenStore = sourceCode.parserServices.getTemplateBodyTokenStore?.();

    function canConvert(startTag) {
      const isConvertible = canConvertToVSlot({
        element: startTag.parent,
        sourceCode,
        tokenStore
      });
      return (
        isConvertible && !startTag.attributes.some(isSlotAttribute) && !startTag.attributes.some(isBoundSlotAttribute)
      );
    }

    function fixSlotScopeToVSlot({ fixer, scopeAttribute }) {
      const element = scopeAttribute.parent.parent;
      const scopeValue = scopeAttribute.value ? `=${sourceCode.getText(scopeAttribute.value)}` : "";
      const replaceText = `v-slot${scopeValue}`;
      if (element.name === "template") {
        return [fixer.replaceText(scopeAttribute, replaceText)];
      }

      const tokenBefore = tokenStore.getTokenBefore(scopeAttribute);
      return [
        fixer.removeRange([tokenBefore.range[1], scopeAttribute.range[1]]),
        fixer.insertTextBefore(element, `<template ${replaceText}>\n`),
        fixer.insertTextAfter(element, "\n</template>")
      ];
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='slot-scope']"(scopeAttribute) {
          context.report({
            node: scopeAttribute.key,
            messageId: "forbiddenSlotScopeAttribute",
            fix: fixer =>
              canConvert(scopeAttribute.parent)
                ? fixSlotScopeToVSlot({
                    fixer,
                    scopeAttribute
                  })
                : null
          });
        }
      }
    });
  }
};
