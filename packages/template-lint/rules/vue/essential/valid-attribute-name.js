import { isXmlName } from "#template-lint/src/support/vue/ast/xml-name.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

/** eslint-plugin-vue's `vue/valid-attribute-name` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "require valid attribute names",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-attribute-name.html"
    },
    fixable: null,
    schema: [],
    messages: {
      attribute: "Attribute name {{name}} is not valid."
    }
  },
  create(context) {
    return context.sourceCode.parserServices.defineTemplateBodyVisitor({
      VAttribute(node) {
        if (isCustomComponent({ node: node.parent.parent })) {
          return;
        }

        const name = typeof node.key.name === "string" ? node.key.name : node.key.name.name;
        const { argument } = node.key;
        const isInvalidBinding =
          name === "bind" && node.directive && argument?.type === "VIdentifier" && !isXmlName(argument.name);
        if (isInvalidBinding) {
          context.report({
            node,
            messageId: "attribute",
            data: {
              name: argument.name
            }
          });
        }

        const isInvalidAttribute = !node.directive && !isXmlName(name);
        if (isInvalidAttribute) {
          context.report({
            node,
            messageId: "attribute",
            data: {
              name
            }
          });
        }
      }
    });
  }
};
