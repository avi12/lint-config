import { getStaticPropertyName, isDef, skipTSAsExpression } from "#template-lint/src/support/vue/ast/ast.js";
import {
  getComponentPropsFromOptions,
  hasWithDefaults,
  inferRuntimeType
} from "#template-lint/src/support/vue/component/component-definitions.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import {
  defineScriptSetupVisitor,
  getDefaultPropExpressionsForPropsDestructure,
  getLeftOfDefineProps,
  getWithDefaultsPropExpressions
} from "#template-lint/src/support/vue/script-setup/script-setup.js";

const NATIVE_TYPES = new Set(["String", "Number", "Boolean", "Function", "Object", "Array", "Symbol"]);

function isValueNodeOfBooleanType(value) {
  if (value.type === "Identifier" && value.name === "Boolean") {
    return true;
  }

  if (value.type !== "ArrayExpression") {
    return false;
  }

  const elements = value.elements.filter(isDef);
  return elements.length === 1 && elements[0].type === "Identifier" && elements[0].name === "Boolean";
}

function hasOption({ propValue, name, isMatching = () => true }) {
  return propValue.properties.some(
    property => property.type === "Property" && getStaticPropertyName(property) === name && isMatching(property)
  );
}

function isWithoutDefaultValue(prop) {
  switch (prop.value.type) {
    case "ObjectExpression": {
      const isRequired = hasOption({
        propValue: prop.value,
        name: "required",
        isMatching: property => property.value.type === "Literal" && property.value.value === true
      });
      return (
        !isRequired &&
        !hasOption({
          propValue: prop.value,
          name: "default"
        })
      );
    }
    case "Identifier": {
      return NATIVE_TYPES.has(prop.value.name);
    }
    case "CallExpression":
    case "MemberExpression": {
      return false;
    }
    default: {
      return true;
    }
  }
}

function isBooleanProp(prop) {
  const value = skipTSAsExpression(prop.value);
  if (isValueNodeOfBooleanType(value)) {
    return true;
  }

  return (
    value.type === "ObjectExpression" &&
    value.properties.some(
      property =>
        property.type === "Property" &&
        property.key.type === "Identifier" &&
        property.key.name === "type" &&
        isValueNodeOfBooleanType(property.value)
    )
  );
}

/** eslint-plugin-vue's `vue/require-default-prop` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "require default value for props",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/require-default-prop.html"
    },
    fixable: null,
    schema: [],
    messages: {
      missingDefault: "Prop '{{propName}}' requires default value to be set."
    }
  },
  create(context) {
    function report({ node, propName }) {
      context.report({
        node,
        messageId: "missingDefault",
        data: {
          propName
        }
      });
    }

    function runtimeTypesOf(member) {
      if (member.type === "TSMethodSignature") {
        return ["Function"];
      }

      if (!member.typeAnnotation) {
        return ["null"];
      }

      return inferRuntimeType({
        context,
        node: member.typeAnnotation.typeAnnotation
      });
    }

    function processObjectProp({ prop, shouldIgnore }) {
      const isSkipped =
        prop.node.shorthand || !isWithoutDefaultValue(prop) || isBooleanProp(prop) || shouldIgnore?.(prop);
      if (isSkipped) {
        return;
      }

      report({
        node: prop.node,
        propName: prop.propName ?? `[${context.sourceCode.getText(prop.node.key)}]`
      });
    }

    function processProps({ props, shouldIgnore }) {
      for (const prop of props) {
        if (prop.type === "object") {
          processObjectProp({
            prop,
            shouldIgnore
          });
          continue;
        }

        if (prop.type !== "type") {
          continue;
        }

        const types = prop.types ?? runtimeTypesOf(prop.node);
        const isBooleanOnly = types.length === 1 && types[0] === "Boolean";
        if (prop.required || isBooleanOnly || shouldIgnore?.(prop)) {
          continue;
        }

        report({
          node: prop.node,
          propName: prop.propName
        });
      }
    }

    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(node, props) {
            const isWithDefaults = hasWithDefaults(node);
            const defaultsByWithDefaults = getWithDefaultsPropExpressions({
              context,
              node
            });
            const isUsingPropsDestructure = getLeftOfDefineProps(node)?.type === "ObjectPattern";
            const defaultsByAssignmentPatterns = getDefaultPropExpressionsForPropsDestructure(node);
            processProps({
              props,
              shouldIgnore: prop =>
                (prop.type === "type" &&
                  ((!isWithDefaults && !isUsingPropsDestructure) ||
                    defaultsByWithDefaults.hasUnknown ||
                    Boolean(defaultsByWithDefaults.props[prop.propName]))) ||
                (isUsingPropsDestructure &&
                  (prop.propName === null ||
                    prop.propName === undefined ||
                    Boolean(defaultsByAssignmentPatterns[prop.propName])))
            });
          }
        }
      }),
      executeOnVue({
        context,
        callback(objectNode) {
          processProps({
            props: getComponentPropsFromOptions(objectNode)
          });
        }
      })
    );
  }
};
