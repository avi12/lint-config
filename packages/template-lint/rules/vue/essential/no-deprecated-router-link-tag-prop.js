import { getAttribute, getDirective } from "#template-lint/src/support/vue/ast/ast.js";
import { kebabCase, pascalCase } from "#template-lint/src/support/vue/ast/casing.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const DEFAULT_COMPONENTS = ["RouterLink"];

function getComponentNames(context) {
  const components = context.options[0]?.components ?? DEFAULT_COMPONENTS;
  return new Set(components.flatMap(component => [kebabCase(component), pascalCase(component)]));
}

function getTagKey(node) {
  const tagAttribute = getAttribute({
    node,
    name: "tag"
  });
  if (tagAttribute) {
    return tagAttribute.key;
  }

  const argument = getDirective({
    node,
    name: "bind",
    argument: "tag"
  })?.key.argument;
  return argument?.type === "VIdentifier" ? argument : null;
}

/** eslint-plugin-vue's `vue/no-deprecated-router-link-tag-prop` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `tag` property on `RouterLink` (in Vue.js 3.0.0+)"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          components: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true,
            minItems: 1
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      deprecated: "'tag' property on '{{element}}' component is deprecated. Use scoped slots instead."
    }
  },
  create(context) {
    const components = getComponentNames(context);
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          if (!components.has(node.rawName)) {
            return;
          }

          const tagKey = getTagKey(node);
          if (tagKey) {
            context.report({
              node: tagKey,
              messageId: "deprecated",
              data: {
                element: node.rawName
              }
            });
          }
        }
      }
    });
  }
};
