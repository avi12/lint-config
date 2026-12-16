import { hasAttribute } from "#template-lint/src/support/vue/ast/ast.js";
import { camelCase, isCamelCase, isPascalCase, pascalCase } from "#template-lint/src/support/vue/ast/casing.js";
import {
  defineTemplateBodyVisitor,
  executeOnVue,
  getRegisteredComponents
} from "#template-lint/src/support/vue/component/visitors.js";
import {
  isHtmlElementNode,
  isHtmlWellKnownElementName,
  isMathElementNode,
  isMathWellKnownElementName,
  isSvgElementNode,
  isSvgWellKnownElementName
} from "#template-lint/src/support/vue/template/elements.js";

const VUE_PREFIX = "vue:";

function isWellKnownElement(node) {
  const isKnownNamespace = isHtmlElementNode(node) || isSvgElementNode(node) || isMathElementNode(node);
  return (
    !isKnownNamespace ||
    isHtmlWellKnownElementName(node.rawName) ||
    isSvgWellKnownElementName(node.rawName) ||
    isMathWellKnownElementName(node.rawName)
  );
}

function isUsed({ name, usedComponents }) {
  const isCased = isPascalCase(name) || isCamelCase(name);
  if (!isCased) {
    return usedComponents.has(name);
  }

  return [...usedComponents].some(
    used => !used.includes("_") && (name === pascalCase(used) || name === camelCase(used))
  );
}

/** eslint-plugin-vue's `vue/no-unused-components`: registered components the template never uses */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow registering components that are not used inside templates",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          ignoreWhenBindingPresent: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unused: 'The "{{name}}" component has been registered but not used.'
    }
  },
  create(context) {
    const shouldIgnoreWhenBindingPresent = context.options[0]?.ignoreWhenBindingPresent ?? true;
    const usedComponents = new Set();
    let registeredComponents = [];
    let shouldIgnoreReporting = false;
    let templateLocation;
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          if (!isWellKnownElement(node)) {
            usedComponents.add(node.rawName);
          }
        },
        "VAttribute[directive=true][key.name.name='bind'][key.argument.name='is'], VAttribute[directive=true][key.name.name='is']"(
          node
        ) {
          const expression = node.value?.type === "VExpressionContainer" ? node.value.expression : null;
          if (!expression) {
            return;
          }

          if (expression.type === "Literal") {
            usedComponents.add(expression.value);
          } else if (shouldIgnoreWhenBindingPresent) {
            shouldIgnoreReporting = true;
          }
        },
        "VAttribute[directive=false][key.name='is']"(node) {
          if (!node.value) {
            return;
          }

          const { value } = node.value;
          usedComponents.add(value.startsWith(VUE_PREFIX) ? value.slice(VUE_PREFIX.length) : value);
        },
        "VElement[name='template']"(node) {
          templateLocation ||= node.loc.start;
        },
        "VElement[name='template']:exit"(node) {
          const isSkipped =
            shouldIgnoreReporting ||
            node.loc.start !== templateLocation ||
            hasAttribute({
              node,
              name: "src"
            });
          if (isSkipped) {
            return;
          }

          for (const { node: registered, name } of registeredComponents) {
            if (
              !isUsed({
                name,
                usedComponents
              })
            ) {
              context.report({
                node: registered,
                messageId: "unused",
                data: {
                  name
                }
              });
            }
          }
        }
      },
      scriptVisitor: executeOnVue({
        context,
        callback(object) {
          registeredComponents = getRegisteredComponents(object);
        }
      })
    });
  }
};
