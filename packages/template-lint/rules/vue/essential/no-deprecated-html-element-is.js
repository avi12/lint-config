import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import {
  isHtmlWellKnownElementName,
  isMathWellKnownElementName,
  isSvgWellKnownElementName
} from "#template-lint/src/support/vue/template/elements.js";

function isValidElement(node) {
  return (
    !isHtmlWellKnownElementName(node.rawName) &&
    !isSvgWellKnownElementName(node.rawName) &&
    !isMathWellKnownElementName(node.rawName)
  );
}

/** eslint-plugin-vue's `vue/no-deprecated-html-element-is`: `is` on a plain HTML element */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated the `is` attribute on HTML elements (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "The `is` attribute on HTML element are deprecated."
    }
  },
  create(context) {
    function report(node) {
      context.report({
        node,
        loc: node.loc,
        messageId: "unexpected"
      });
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='bind'][key.argument.name='is']"(node) {
          if (!isValidElement(node.parent.parent)) {
            report(node);
          }
        },
        "VAttribute[directive=false][key.name='is']"(node) {
          const isVueComponentValue = node.value?.value.startsWith("vue:");
          const isDeprecated = !isValidElement(node.parent.parent) && !isVueComponentValue;
          if (isDeprecated) {
            report(node);
          }
        }
      }
    });
  }
};
