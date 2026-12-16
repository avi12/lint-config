import { getDirective, hasAttribute, hasDirective, isVElement } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

function isValidBindAppear(vBindAppear) {
  const expression = vBindAppear.value?.expression;
  return !expression || expression.type !== "Literal" || expression.value !== false;
}

function createDirectiveList(directives) {
  let text = "";
  for (const [index, directive] of directives.entries()) {
    if (index === 0) {
      text += `\`v-${directive}\``;
    } else if (index < directives.length - 1) {
      text += `, \`v-${directive}\``;
    } else {
      text += ` or \`v-${directive}\``;
    }
  }

  return text;
}

/** eslint-plugin-vue's `vue/require-toggle-inside-transition` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "require control the display of the content inside `<transition>`"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          additionalDirectives: {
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
      expected: "The element inside `<transition>` is expected to have a {{allowedDirectives}} directive."
    }
  },
  create(context) {
    const allowedDirectives = ["if", "show", ...(context.options[0]?.additionalDirectives ?? [])];
    const allowedDirectivesString = createDirectiveList(allowedDirectives);

    function verifyInsideElement(element) {
      if (isCustomComponent({ node: element })) {
        return;
      }

      const { parent } = element;
      const vBindAppear = getDirective({
        node: parent,
        name: "bind",
        argument: "appear"
      });
      const isAppearing =
        hasAttribute({
          node: parent,
          name: "appear"
        }) ||
        (vBindAppear && isValidBindAppear(vBindAppear));
      if (isAppearing) {
        return;
      }

      const isToggled =
        element.name === "slot" ||
        allowedDirectives.some(directive =>
          hasDirective({
            node: element,
            name: directive
          })
        ) ||
        hasDirective({
          node: element,
          name: "bind",
          argument: "key"
        });
      if (isToggled) {
        return;
      }

      context.report({
        node: element.startTag,
        loc: element.startTag.loc,
        messageId: "expected",
        data: {
          allowedDirectives: allowedDirectivesString
        }
      });
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VElement[name='transition'] > VElement"(node) {
          if (node.parent.children.find(isVElement) !== node) {
            return;
          }

          verifyInsideElement(node);
        }
      }
    });
  }
};
