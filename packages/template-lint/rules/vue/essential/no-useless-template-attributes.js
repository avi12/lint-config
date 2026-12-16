import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const SPECIAL_TEMPLATE_DIRECTIVES = new Set(["if", "else", "else-if", "for", "slot"]);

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

function isFragmentTemplateAttribute(attribute) {
  if (attribute.directive) {
    const directiveName = attribute.key.name.name;
    const isFragmentDirective =
      directiveName === "slot-scope" || directiveName === "scope" || SPECIAL_TEMPLATE_DIRECTIVES.has(directiveName);
    if (isFragmentDirective) {
      return true;
    }
  }

  return getKeyName(attribute) === "slot";
}

/** eslint-plugin-vue's `vue/no-useless-template-attributes`: attributes a fragment `<template>` drops */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow useless attribute on `<template>`",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedAttr: "Unexpected useless attribute on `<template>`.",
      unexpectedDir: "Unexpected useless directive on `<template>`."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VElement[name='template'][parent.type='VElement'] > VStartTag"(node) {
          if (!node.attributes.some(isFragmentTemplateAttribute)) {
            return;
          }

          for (const attribute of node.attributes) {
            if (isFragmentTemplateAttribute(attribute) || getKeyName(attribute) === "key") {
              continue;
            }

            context.report({
              node: attribute,
              messageId: attribute.directive ? "unexpectedDir" : "unexpectedAttr"
            });
          }
        }
      }
    });
  }
};
