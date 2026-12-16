import { kebabCase, pascalCase } from "#template-lint/src/support/vue/ast/casing.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

/** eslint-plugin-vue's `vue/no-v-text-v-html-on-component`: `v-text`/`v-html` on a component */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow v-text / v-html on component",
      categories: ["vue2-essential", "vue3-essential"]
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          allow: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          },
          ignoreElementNamespaces: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      disallow: "Using {{directiveName}} on component may break component's content."
    }
  },
  create(context) {
    const options = context.options[0] || {};
    const allow = new Set(options.allow);
    const shouldIgnoreElementNamespaces = options.ignoreElementNamespaces === true;
    function isAllowedComponent(node) {
      const componentName = node.rawName;
      return allow.has(componentName) || allow.has(pascalCase(componentName)) || allow.has(kebabCase(componentName));
    }

    function verify(node) {
      const element = node.parent.parent;
      if (
        isCustomComponent({
          node: element,
          shouldIgnoreElementNamespaces
        }) &&
        !isAllowedComponent(element)
      ) {
        context.report({
          node,
          loc: node.loc,
          messageId: "disallow",
          data: {
            directiveName: `v-${node.key.name.name}`
          }
        });
      }
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='text']": verify,
        "VAttribute[directive=true][key.name.name='html']": verify
      }
    });
  }
};
