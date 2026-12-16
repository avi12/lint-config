import { skipChainExpression, skipTSAsExpression } from "#template-lint/src/support/vue/ast/ast.js";
import { capitalize } from "#template-lint/src/support/vue/ast/casing.js";
import {
  getComponentModelFromDefineModel,
  getComponentPropsFromDefineProps,
  getComponentPropsFromOptions,
  inferRuntimeType
} from "#template-lint/src/support/vue/component/component-definitions.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import {
  defineScriptSetupVisitor,
  getDefaultPropExpressionsForPropsDestructure,
  getWithDefaultsPropExpressions
} from "#template-lint/src/support/vue/script-setup/script-setup.js";

const NATIVE_TYPES = new Set(["String", "Number", "Boolean", "Function", "Object", "Array", "Symbol", "BigInt"]);
const FUNCTION_VALUE_TYPES = new Set(["Function", "Object", "Array"]);
const SCRIPT_SETUP_PROP_TYPES = new Set(["type", "infer-type", "object"]);

function getPropertyNode({ object, name }) {
  return (
    object.properties.find(
      property =>
        property.type === "Property" &&
        !property.computed &&
        property.key.type === "Identifier" &&
        property.key.name === name
    ) ?? null
  );
}

function getTypes(targetNode) {
  const node = skipTSAsExpression(targetNode);
  if (node.type === "Identifier") {
    return [node.name];
  }

  if (node.type !== "ArrayExpression") {
    return [];
  }

  return node.elements.filter(item => item?.type === "Identifier").map(item => item.name);
}

function getFunctionValueType(node) {
  if (node.type === "ArrowFunctionExpression" && node.expression) {
    const valueType = getValueType(node.body);
    return {
      isFunction: true,
      isExpression: true,
      type: "Function",
      functionBody: node.body,
      returnType: valueType ? valueType.type : null
    };
  }

  return {
    isFunction: true,
    isExpression: false,
    type: "Function",
    functionBody: node.body,
    returnTypes: []
  };
}

function getValueType(targetNode) {
  const node = skipChainExpression(targetNode);
  switch (node.type) {
    case "CallExpression":
      return node.callee.type === "Identifier" && NATIVE_TYPES.has(node.callee.name)
        ? {
            isFunction: false,
            type: node.callee.name
          }
        : null;
    case "TemplateLiteral":
      return {
        isFunction: false,
        type: "String"
      };
    case "Literal": {
      if (node.value === null && !node.bigint) {
        return null;
      }

      const type = node.bigint ? "BigInt" : capitalize(typeof node.value);
      return NATIVE_TYPES.has(type)
        ? {
            isFunction: false,
            type
          }
        : null;
    }
    case "ArrayExpression":
      return {
        isFunction: false,
        type: "Array"
      };
    case "ObjectExpression":
      return {
        isFunction: false,
        type: "Object"
      };
    case "FunctionExpression":
    case "ArrowFunctionExpression":
      return getFunctionValueType(node);
    default:
      return null;
  }
}

/** eslint-plugin-vue's `vue/require-valid-default-prop`: a prop default whose type the prop does not allow */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce props default values to be valid",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      invalidType: "Type of the default value for '{{name}}' prop must be a {{types}}."
    }
  },
  create(context) {
    const vueObjectPropsContexts = new Map();
    const scriptSetupPropsContexts = [];
    const defineModelPropsContexts = [];
    let scopeStack = null;

    function report({ node, prop, expectedTypeNames }) {
      context.report({
        node,
        messageId: "invalidType",
        data: {
          name: prop.propName ?? `[${context.sourceCode.getText(prop.node.key)}]`,
          types: [...expectedTypeNames].join(" or ").toLowerCase()
        }
      });
    }

    function verifyReturnTypes({ prop, types, defaultType }) {
      for (const returnType of defaultType.returnTypes) {
        if (!types.has(returnType.type)) {
          report({
            node: returnType.node,
            prop,
            expectedTypeNames: types
          });
        }
      }
    }

    function collectDefaultContext({ defaultDefinition, prop, typeNames, propContexts }) {
      const defaultType = getValueType(defaultDefinition.expression);
      if (!defaultType) {
        return;
      }

      const isAssignment = defaultDefinition.source === "assignment";
      if (!defaultType.isFunction) {
        const isValid =
          typeNames.has(defaultType.type) && (isAssignment || !FUNCTION_VALUE_TYPES.has(defaultType.type));
        if (!isValid) {
          report({
            node: defaultDefinition.expression,
            prop,
            expectedTypeNames: isAssignment
              ? typeNames
              : [...typeNames].map(type => (FUNCTION_VALUE_TYPES.has(type) ? "Function" : type))
          });
        }

        return;
      }

      if (typeNames.has("Function")) {
        return;
      }

      if (isAssignment) {
        report({
          node: defaultDefinition.expression,
          prop,
          expectedTypeNames: typeNames
        });
        return;
      }

      if (!defaultType.isExpression) {
        propContexts.push({
          prop,
          types: typeNames,
          defaultType
        });
        return;
      }

      if (defaultType.returnType && !typeNames.has(defaultType.returnType)) {
        report({
          node: defaultType.functionBody,
          prop,
          expectedTypeNames: typeNames
        });
      }
    }

    function getPropDefinition(prop) {
      if (prop.type !== "object") {
        return {
          typeList: prop.types,
          defaults: []
        };
      }

      if (prop.value.type !== "ObjectExpression") {
        return {
          typeList: getTypes(prop.value),
          defaults: []
        };
      }

      const type = getPropertyNode({
        object: prop.value,
        name: "type"
      });
      if (!type) {
        return null;
      }

      const defaultProperty = getPropertyNode({
        object: prop.value,
        name: "default"
      });
      return {
        typeList: getTypes(type.value),
        defaults: defaultProperty
          ? [
              {
                source: "defaultProperty",
                expression: defaultProperty.value
              }
            ]
          : []
      };
    }

    function processPropDefinitions({ props, otherDefaultProvider }) {
      const propContexts = [];
      for (const prop of props) {
        const definition = getPropDefinition(prop);
        if (!definition) {
          continue;
        }

        const defaults = [...definition.defaults];
        if (prop.propName !== null && prop.propName !== undefined) {
          defaults.push(...otherDefaultProvider(prop.propName));
        }

        const typeNames = new Set(definition.typeList.filter(item => NATIVE_TYPES.has(item)));
        if (defaults.length === 0 || typeNames.size === 0) {
          continue;
        }

        for (const defaultDefinition of defaults) {
          collectDefaultContext({
            defaultDefinition,
            prop,
            typeNames,
            propContexts
          });
        }
      }

      return propContexts;
    }

    function attachReturnTypes({ node, propContexts }) {
      for (const { defaultType } of propContexts) {
        if (node.body === defaultType.functionBody) {
          scopeStack.returnTypes = defaultType.returnTypes;
        }
      }
    }

    function noOtherDefaults() {
      return [];
    }

    return compositingVisitors(
      {
        ":function"(node) {
          scopeStack = {
            upper: scopeStack,
            body: node.body,
            returnTypes: null
          };
        },
        ReturnStatement(node) {
          if (!scopeStack?.returnTypes || !node.argument) {
            return;
          }

          const type = getValueType(node.argument);
          if (type) {
            scopeStack.returnTypes.push({
              type: type.type,
              node: node.argument
            });
          }
        },
        ":function:exit"() {
          scopeStack &&= scopeStack.upper;
        }
      },
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(object) {
            const props = getComponentPropsFromOptions(object).filter(
              prop => prop.type === "object" && prop.value.type === "ObjectExpression"
            );
            vueObjectPropsContexts.set(
              object,
              processPropDefinitions({
                props,
                otherDefaultProvider: noOtherDefaults
              })
            );
          },
          ":function"(node, { node: vueNode }) {
            const propContexts = vueObjectPropsContexts.get(vueNode);
            if (propContexts && scopeStack) {
              attachReturnTypes({
                node,
                propContexts
              });
            }
          },
          onVueObjectExit(object) {
            for (const propContext of vueObjectPropsContexts.get(object) ?? []) {
              verifyReturnTypes(propContext);
            }
          }
        }
      }),
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(node) {
            const props = getComponentPropsFromDefineProps({
              context,
              node
            }).filter(prop => SCRIPT_SETUP_PROP_TYPES.has(prop.type));
            const { props: defaultsByWithDefaults } = getWithDefaultsPropExpressions({
              context,
              node
            });
            const defaultsByAssignmentPatterns = getDefaultPropExpressionsForPropsDestructure(node);
            const propContexts = processPropDefinitions({
              props,
              *otherDefaultProvider(propName) {
                const withDefaults = defaultsByWithDefaults[propName];
                if (withDefaults) {
                  yield {
                    source: "withDefaults",
                    expression: withDefaults
                  };
                }

                const assignmentPattern = defaultsByAssignmentPatterns[propName];
                if (assignmentPattern) {
                  yield {
                    source: "assignment",
                    expression: assignmentPattern.expression
                  };
                }
              }
            });
            scriptSetupPropsContexts.push({
              node,
              props: propContexts
            });
          },
          ":function"(node) {
            if (!scopeStack) {
              return;
            }

            for (const contexts of [scriptSetupPropsContexts, defineModelPropsContexts]) {
              const data = contexts.at(-1);
              if (data) {
                attachReturnTypes({
                  node,
                  propContexts: data.props
                });
              }
            }
          },
          onDefinePropsExit() {
            for (const propContext of scriptSetupPropsContexts.pop()?.props ?? []) {
              verifyReturnTypes(propContext);
            }
          },
          onDefineModelEnter(node) {
            const model = getComponentModelFromDefineModel({ node });
            const options = model.options && skipTSAsExpression(model.options);
            let syntheticProp = null;
            let defaultFromOptions = null;
            if (model.typeNode) {
              syntheticProp = {
                type: "infer-type",
                propName: model.name.modelName,
                node: model.typeNode,
                required: false,
                types: inferRuntimeType({
                  context,
                  node: model.typeNode
                })
              };

              if (options?.type === "ObjectExpression") {
                defaultFromOptions = getPropertyNode({
                  object: options,
                  name: "default"
                });
              }
            } else if (options?.type === "ObjectExpression") {
              syntheticProp = {
                type: "object",
                propName: model.name.modelName,
                key: options,
                value: options,
                node
              };
            }

            if (!syntheticProp) {
              return;
            }

            const propContexts = processPropDefinitions({
              props: [syntheticProp],
              *otherDefaultProvider() {
                if (defaultFromOptions) {
                  yield {
                    source: "defaultProperty",
                    expression: defaultFromOptions.value
                  };
                }
              }
            });
            defineModelPropsContexts.push({
              node,
              props: propContexts
            });
          },
          onDefineModelExit() {
            for (const propContext of defineModelPropsContexts.pop()?.props ?? []) {
              verifyReturnTypes(propContext);
            }
          }
        }
      })
    );
  }
};
