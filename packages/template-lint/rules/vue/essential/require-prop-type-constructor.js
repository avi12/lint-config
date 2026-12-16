import { findProperty, getStringLiteralValue, isDef } from "#template-lint/src/support/vue/ast/ast.js";
import { getComponentPropsFromOptions } from "#template-lint/src/support/vue/component/component-definitions.js";
import { executeOnVueComponent } from "#template-lint/src/support/vue/component/component-executors.js";
import { compositingVisitors } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const FORBIDDEN_TYPES = new Set(["Literal", "TemplateLiteral", "BinaryExpression", "UpdateExpression"]);

function isForbiddenType(node) {
  const isNullLiteral = node.type === "Literal" && node.value === null && !node.bigint;
  return FORBIDDEN_TYPES.has(node.type) && !isNullLiteral;
}

/** eslint-plugin-vue's `vue/require-prop-type-constructor`: a prop `type` that is not a constructor */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "require prop type to be a constructor",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: "code",
    schema: [],
    messages: {
      propTypeConstructor: 'The "{{name}}" property should be a constructor.'
    }
  },
  create(context) {
    function checkPropertyNode({ propName, node }) {
      const nodes = node.type === "ArrayExpression" ? node.elements.filter(isDef) : [node];
      for (const prop of nodes) {
        if (!isForbiddenType(prop)) {
          continue;
        }

        context.report({
          node: prop,
          messageId: "propTypeConstructor",
          data: {
            name: propName
          },
          fix(fixer) {
            const isStringLike = prop.type === "Literal" || prop.type === "TemplateLiteral";
            const newText = isStringLike
              ? getStringLiteralValue({
                  node: prop,
                  shouldOnlyAcceptStrings: true
                })
              : null;
            return newText ? fixer.replaceText(prop, newText) : null;
          }
        });
      }
    }

    function verifyProps(props) {
      for (const prop of props) {
        if (prop.type !== "object" || (prop.propName ?? null) === null) {
          continue;
        }

        if (isForbiddenType(prop.value) || prop.value.type === "ArrayExpression") {
          checkPropertyNode({
            propName: prop.propName,
            node: prop.value
          });
          continue;
        }

        const typeProperty =
          prop.value.type === "ObjectExpression"
            ? findProperty({
                node: prop.value,
                name: "type"
              })
            : null;
        if (typeProperty) {
          checkPropertyNode({
            propName: prop.propName,
            node: typeProperty.value
          });
        }
      }
    }

    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(_node, props) {
            verifyProps(props);
          }
        }
      }),
      executeOnVueComponent({
        context,
        callback(object) {
          verifyProps(getComponentPropsFromOptions(object));
        }
      })
    );
  }
};
