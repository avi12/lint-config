import { isVElement } from "#template-lint/src/support/vue/ast/ast.js";
import { kebabCase, pascalCase } from "#template-lint/src/support/vue/ast/casing.js";
import { toRegExpGroupMatcher } from "#template-lint/src/support/vue/ast/regexp.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { canConvertToVSlot } from "#template-lint/src/support/vue/template/v-slot-conversion.js";

const INVALID_SLOT_NAME = /[^\w-]/u;

function isScopeAttribute(attribute) {
  return (
    attribute.directive === true &&
    attribute.key.name &&
    (attribute.key.name.name === "slot-scope" || attribute.key.name.name === "scope")
  );
}

/** eslint-plugin-vue's `vue/no-deprecated-slot-attribute` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow deprecated `slot` attribute (in Vue.js 2.6.0+)"
    },
    fixable: "code",
    schema: [
      {
        type: "object",
        properties: {
          ignore: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          },
          ignoreParents: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      forbiddenSlotAttribute: "`slot` attributes are deprecated."
    }
  },
  create(context) {
    const { ignore = [], ignoreParents = [] } = context.options[0] ?? {};
    const isAnyIgnored = toRegExpGroupMatcher(ignore);
    const isParentIgnored = toRegExpGroupMatcher(ignoreParents);
    const { sourceCode } = context;
    const tokenStore = sourceCode.parserServices.getTemplateBodyTokenStore?.();

    function canConvert(slotAttribute) {
      return canConvertToVSlot({
        element: slotAttribute.parent.parent,
        sourceCode,
        tokenStore
      });
    }

    function canConvertFromSlotToVSlot(slotAttribute) {
      if (!canConvert(slotAttribute)) {
        return false;
      }

      return !slotAttribute.value || !INVALID_SLOT_NAME.test(slotAttribute.value.value);
    }

    function canConvertFromVBindSlotToVSlot(slotAttribute) {
      return (
        canConvert(slotAttribute) && (!slotAttribute.value || slotAttribute.value.expression?.type === "Identifier")
      );
    }

    function* fixSlotToVSlot({ fixer, slotAttribute, slotName, isVBind }) {
      const startTag = slotAttribute.parent;
      const scopeAttribute = startTag.attributes.find(isScopeAttribute);
      let nameArgument = "";
      if (slotName) {
        nameArgument = isVBind ? `:[${slotName}]` : `:${slotName}`;
      }

      const scopeValue = scopeAttribute?.value ? `=${sourceCode.getText(scopeAttribute.value)}` : "";
      const replaceText = `v-slot${nameArgument}${scopeValue}`;
      const element = startTag.parent;
      if (element.name === "template") {
        yield fixer.replaceText(slotAttribute || scopeAttribute, replaceText);

        if (slotAttribute && scopeAttribute) {
          yield fixer.remove(scopeAttribute);
        }

        return;
      }

      yield fixer.remove(slotAttribute || scopeAttribute);

      if (slotAttribute && scopeAttribute) {
        yield fixer.remove(scopeAttribute);
      }

      const vFor = startTag.attributes.find(attribute => attribute.directive && attribute.key.name.name === "for");
      const vForText = vFor ? `${sourceCode.getText(vFor)} ` : "";
      if (vFor) {
        yield fixer.remove(vFor);
      }

      yield fixer.insertTextBefore(element, `<template ${vForText}${replaceText}>\n`);
      yield fixer.insertTextAfter(element, "\n</template>");
    }

    function isIgnored(slotAttribute) {
      const component = slotAttribute.parent.parent;
      const componentName = component.rawName;
      if (isAnyIgnored(componentName, pascalCase(componentName), kebabCase(componentName))) {
        return true;
      }

      const { parent } = component;
      return isVElement(parent) && isParentIgnored(parent.rawName);
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=false][key.name='slot']"(slotAttribute) {
          if (isIgnored(slotAttribute)) {
            return;
          }

          context.report({
            node: slotAttribute.key,
            messageId: "forbiddenSlotAttribute",
            *fix(fixer) {
              if (!canConvertFromSlotToVSlot(slotAttribute)) {
                return;
              }

              yield* fixSlotToVSlot({
                fixer,
                slotAttribute,
                slotName: slotAttribute.value?.value,
                isVBind: false
              });
            }
          });
        },
        "VAttribute[directive=true][key.name.name='bind'][key.argument.name='slot']"(slotAttribute) {
          if (isIgnored(slotAttribute)) {
            return;
          }

          context.report({
            node: slotAttribute.key,
            messageId: "forbiddenSlotAttribute",
            *fix(fixer) {
              if (!canConvertFromVBindSlotToVSlot(slotAttribute)) {
                return;
              }

              const { expression } = slotAttribute.value ?? {};
              yield* fixSlotToVSlot({
                fixer,
                slotAttribute,
                slotName: expression && sourceCode.getText(expression).trim(),
                isVBind: true
              });
            }
          });
        }
      }
    });
  }
};
