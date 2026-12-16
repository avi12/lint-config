import { findProperty } from "#template-lint/src/support/vue/ast/ast.js";
import { getComponentPropsFromOptions } from "#template-lint/src/support/vue/component/component-definitions.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

function objectHasType(node) {
  const typeProperty = findProperty({
    node,
    name: "type",
    isMatching: property => property.value.type !== "ArrayExpression" || property.value.elements.length > 0
  });
  return Boolean(
    typeProperty ||
    findProperty({
      node,
      name: "validator"
    })
  );
}

/** Whether a prop option declares a type; null when it cannot tell */
function optionHasType(node) {
  switch (node.type) {
    case "ObjectExpression": {
      return objectHasType(node);
    }
    case "ArrayExpression": {
      return node.elements.length > 0;
    }
    case "FunctionExpression":
    case "ArrowFunctionExpression": {
      return false;
    }
    default: {
      return null;
    }
  }
}

/** eslint-plugin-vue's `vue/require-prop-types` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "require type definitions in props",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/require-prop-types.html"
    },
    fixable: null,
    schema: [],
    messages: {
      requireType: 'Prop "{{name}}" should define at least its type.'
    }
  },
  create(context) {
    function checkProperty(prop) {
      if (prop.type !== "object" && prop.type !== "array") {
        return;
      }

      const isTypedOption = prop.type !== "array" && (optionHasType(prop.value) ?? true);
      if (isTypedOption) {
        return;
      }

      const { node, propName } = prop;
      const name = propName || (node.type === "Identifier" && node.name) || "Unknown prop";
      context.report({
        node,
        messageId: "requireType",
        data: {
          name
        }
      });
    }

    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(_node, props) {
            for (const prop of props) {
              checkProperty(prop);
            }
          },
          onDefineModelEnter(node, model) {
            const isTyped = model.typeNode || (model.options && (optionHasType(model.options) ?? true));
            if (isTyped) {
              return;
            }

            context.report({
              node: model.options || node,
              messageId: "requireType",
              data: {
                name: model.name.modelName
              }
            });
          }
        }
      }),
      executeOnVue({
        context,
        callback(objectNode) {
          for (const prop of getComponentPropsFromOptions(objectNode)) {
            checkProperty(prop);
          }
        }
      })
    );
  }
};
