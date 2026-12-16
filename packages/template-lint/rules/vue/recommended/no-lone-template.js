import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const SPECIAL_TEMPLATE_DIRECTIVES = new Set(["if", "else", "else-if", "for", "slot"]);
const SCOPE_DIRECTIVES = new Set(["slot-scope", "scope"]);
const ACCESSIBLE_KEYS = new Set(["id", "ref"]);

function getKeyName(attribute) {
  if (!attribute.directive) {
    return attribute.key.name;
  }

  const isStaticBind =
    attribute.key.name.name === "bind" &&
    attribute.key.argument &&
    attribute.key.argument.type !== "VExpressionContainer";
  return isStaticBind ? attribute.key.argument.name : null;
}

function isSpecialAttribute(attribute) {
  const isSpecialDirective =
    attribute.directive &&
    (SCOPE_DIRECTIVES.has(attribute.key.name.name) || SPECIAL_TEMPLATE_DIRECTIVES.has(attribute.key.name.name));
  return isSpecialDirective || getKeyName(attribute) === "slot";
}

/** eslint-plugin-vue's `vue/no-lone-template` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow unnecessary `<template>`",
      categories: ["vue3-recommended", "vue2-recommended"],
      url: "https://eslint.vuejs.org/rules/no-lone-template.html"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          ignoreAccessible: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      requireDirective: "`<template>` require directive."
    }
  },
  create(context) {
    const shouldIgnoreAccessible = context.options[0]?.ignoreAccessible === true;
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VElement[name='template'][parent.type='VElement'] > VStartTag"(node) {
          const isAllowed =
            node.attributes.some(attribute => isSpecialAttribute(attribute)) ||
            (shouldIgnoreAccessible && node.attributes.some(attribute => ACCESSIBLE_KEYS.has(getKeyName(attribute))));
          if (isAllowed) {
            return;
          }

          context.report({
            node,
            messageId: "requireDirective"
          });
        }
      }
    });
  }
};
