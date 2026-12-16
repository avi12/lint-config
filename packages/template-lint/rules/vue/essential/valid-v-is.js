import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isHtmlElementNode, isHtmlWellKnownElementName } from "#template-lint/src/support/vue/template/elements.js";
import { isEmptyValueDirective } from "#template-lint/src/support/vue/template/template-attributes.js";

function isValidElement(node) {
  return !isHtmlElementNode(node) || isHtmlWellKnownElementName(node.rawName);
}

/** eslint-plugin-vue's `vue/valid-v-is` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-is` directives"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-is' directives require no argument.",
      unexpectedModifier: "'v-is' directives require no modifier.",
      expectedValue: "'v-is' directives require that attribute value.",
      ownerMustBeHTMLElement: "'v-is' directive must be owned by a native HTML element, but '{{name}}' is not."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='is']"(node) {
          if (node.key.argument) {
            context.report({
              node: node.key.argument,
              messageId: "unexpectedArgument"
            });
          }

          const lastModifier = node.key.modifiers.at(-1);
          if (lastModifier) {
            context.report({
              node,
              loc: {
                start: node.key.modifiers[0].loc.start,
                end: lastModifier.loc.end
              },
              messageId: "unexpectedModifier"
            });
          }

          if (
            !node.value ||
            isEmptyValueDirective({
              node,
              context
            })
          ) {
            context.report({
              node,
              messageId: "expectedValue"
            });
          }

          const element = node.parent.parent;
          if (isValidElement(element)) {
            return;
          }

          context.report({
            node,
            messageId: "ownerMustBeHTMLElement",
            data: {
              name: element.name
            }
          });
        }
      }
    });
  }
};
