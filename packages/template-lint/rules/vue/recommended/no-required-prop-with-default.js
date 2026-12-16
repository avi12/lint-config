import { findProperty } from "#template-lint/src/support/vue/ast/ast.js";
import { getComponentPropsFromOptions } from "#template-lint/src/support/vue/component/component-definitions.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import {
  defineScriptSetupVisitor,
  getDefaultPropExpressionsForPropsDestructure,
  getWithDefaultsPropExpressions
} from "#template-lint/src/support/vue/script-setup/script-setup.js";

function isAccessorOrComputed(node) {
  return (node.type === "TSMethodSignature" && (node.kind === "get" || node.kind === "set")) || node.computed;
}

/** eslint-plugin-vue's `vue/no-required-prop-with-default`: a required prop that also has a default */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce props with default values to be optional",
      categories: ["vue2-recommended", "vue3-recommended"]
    },
    fixable: "code",
    hasSuggestions: true,
    schema: [
      {
        type: "object",
        properties: {
          autofix: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      requireOptional: 'Prop "{{ key }}" should be optional.',
      fixRequiredProp: "Change this prop to be optional."
    }
  },
  create(context) {
    const canAutoFix = Boolean(context.options[0]?.autofix);
    function report({ prop, fix }) {
      context.report({
        node: prop.node,
        loc: prop.node.loc,
        data: {
          key: prop.propName
        },
        messageId: "requireOptional",
        fix: canAutoFix ? fix : null,
        suggest: canAutoFix
          ? null
          : [
              {
                messageId: "fixRequiredProp",
                fix
              }
            ]
      });
    }

    function handleObjectProp({ prop, defaultProps }) {
      const hasObjectDefault =
        prop.type === "object" &&
        prop.propName &&
        prop.value.type === "ObjectExpression" &&
        (findProperty({
          node: prop.value,
          name: "default"
        }) ||
          defaultProps?.has(prop.propName));
      if (hasObjectDefault) {
        const requiredNode = findProperty({
          node: prop.value,
          name: "required"
        })?.value;
        if (requiredNode?.type === "Literal" && Boolean(requiredNode.value)) {
          report({
            prop,
            fix: fixer => fixer.replaceText(requiredNode, "false")
          });
        }

        return;
      }

      const isRequiredTypeProp = prop.type === "type" && defaultProps?.has(prop.propName) && prop.required;
      const isReported = isRequiredTypeProp && !isAccessorOrComputed(prop.node);
      if (isReported) {
        report({
          prop,
          fix: fixer => fixer.insertTextAfter(prop.key, "?")
        });
      }
    }

    return compositingVisitors(
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(node) {
            for (const prop of getComponentPropsFromOptions(node)) {
              handleObjectProp({ prop });
            }
          }
        }
      }),
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(node, props) {
            const defaultProps = new Set([
              ...Object.keys(
                getWithDefaultsPropExpressions({
                  context,
                  node
                }).props
              ),
              ...Object.keys(getDefaultPropExpressionsForPropsDestructure(node))
            ]);
            for (const prop of props) {
              handleObjectProp({
                prop,
                defaultProps
              });
            }
          }
        }
      })
    );
  }
};
