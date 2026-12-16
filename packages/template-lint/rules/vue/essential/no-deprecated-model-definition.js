import { findProperty, getStringLiteralValue, isStringLiteral } from "#template-lint/src/support/vue/ast/ast.js";
import { executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";

const ALLOWED_PROP_NAMES = new Set(["modelValue", "model-value"]);
const ALLOWED_EVENT_NAMES = new Set(["update:modelValue", "update:model-value"]);

function findPropertyValue({ node, key }) {
  const property = node.properties.find(
    candidate => candidate.type === "Property" && candidate.key.type === "Identifier" && candidate.key.name === key
  );
  return property?.type === "Property" && isStringLiteral(property.value) ? property.value : undefined;
}

function replaceLiteral({ fixer, node, text }) {
  return fixer.replaceTextRange([node.range[0] + 1, node.range[1] - 1], text);
}

function renameSuggestion({ messageId, propName, eventName, newPropName, newEventName }) {
  return {
    messageId,
    *fix(fixer) {
      yield replaceLiteral({
        fixer,
        node: propName,
        text: newPropName
      });
      yield replaceLiteral({
        fixer,
        node: eventName,
        text: newEventName
      });
    }
  };
}

function isVue3Compatible({ propName, eventName }) {
  return (
    Boolean(propName) &&
    Boolean(eventName) &&
    ALLOWED_PROP_NAMES.has(
      getStringLiteralValue({
        node: propName,
        shouldOnlyAcceptStrings: true
      }) ?? ""
    ) &&
    ALLOWED_EVENT_NAMES.has(
      getStringLiteralValue({
        node: eventName,
        shouldOnlyAcceptStrings: true
      }) ?? ""
    )
  );
}

/** eslint-plugin-vue's `vue/no-deprecated-model-definition`: the Vue 2 `model` option */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow deprecated `model` definition (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    hasSuggestions: true,
    schema: [
      {
        type: "object",
        additionalProperties: false,
        properties: {
          allowVue3Compat: {
            type: "boolean"
          }
        }
      }
    ],
    messages: {
      deprecatedModel: "`model` definition is deprecated.",
      vue3Compat:
        "`model` definition is deprecated. You may use the Vue 3-compatible `modelValue`/`update:modelValue` though.",
      changeToModelValue: "Change to `modelValue`/`update:modelValue`.",
      changeToKebabModelValue: "Change to `model-value`/`update:model-value`."
    }
  },
  create(context) {
    const shouldAllowVue3Compat = Boolean(context.options[0]?.allowVue3Compat);
    return executeOnVue({
      context,
      callback(object) {
        const modelProperty = findProperty({
          node: object,
          name: "model"
        });
        if (!modelProperty || modelProperty.value.type !== "ObjectExpression") {
          return;
        }

        if (!shouldAllowVue3Compat) {
          context.report({
            node: modelProperty,
            messageId: "deprecatedModel"
          });
          return;
        }

        const propName = findPropertyValue({
          node: modelProperty.value,
          key: "prop"
        });
        const eventName = findPropertyValue({
          node: modelProperty.value,
          key: "event"
        });
        if (
          isVue3Compatible({
            propName,
            eventName
          })
        ) {
          return;
        }

        const canRename = propName && eventName;
        context.report({
          node: modelProperty,
          messageId: "vue3Compat",
          suggest: canRename
            ? [
                renameSuggestion({
                  messageId: "changeToModelValue",
                  propName,
                  eventName,
                  newPropName: "modelValue",
                  newEventName: "update:modelValue"
                }),
                renameSuggestion({
                  messageId: "changeToKebabModelValue",
                  propName,
                  eventName,
                  newPropName: "model-value",
                  newEventName: "update:model-value"
                })
              ]
            : []
        });
      }
    });
  }
};
