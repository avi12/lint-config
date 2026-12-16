import { iterateProperties } from "#template-lint/src/support/vue/component/component-options.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import { VUE_RESERVED_KEYS } from "#template-lint/src/support/vue/data/reserved-names.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const GROUP_NAMES = ["props", "computed", "data", "asyncData", "methods", "setup"];
const DATA_GROUPS = new Set(["data", "asyncData"]);

/** eslint-plugin-vue's `vue/no-reserved-keys`: keys that overwrite Vue's own, and `_` keys in data */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow overwriting reserved keys",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          reserved: {
            type: "array",
            items: {
              type: "string"
            }
          },
          groups: {
            type: "array",
            items: {
              type: "string"
            }
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      reserved: "Key '{{name}}' is reserved.",
      startsWithUnderscore: "Keys starting with '_' are reserved in '{{name}}' group."
    }
  },
  create(context) {
    const options = context.options[0] ?? {};
    const reservedKeys = new Set([...VUE_RESERVED_KEYS, ...(options.reserved ?? [])]);
    const groups = new Set([...GROUP_NAMES, ...(options.groups ?? [])]);
    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(_node, props) {
            for (const { propName, node } of props) {
              if (propName && reservedKeys.has(propName)) {
                context.report({
                  node,
                  messageId: "reserved",
                  data: {
                    name: propName
                  }
                });
              }
            }
          }
        }
      }),
      executeOnVue({
        context,
        callback(object) {
          for (const property of iterateProperties({
            node: object,
            groups
          })) {
            const isUnderscoreData = DATA_GROUPS.has(property.groupName) && property.name[0] === "_";
            if (isUnderscoreData) {
              context.report({
                node: property.node,
                messageId: "startsWithUnderscore",
                data: {
                  name: property.name
                }
              });
            } else if (reservedKeys.has(property.name)) {
              context.report({
                node: property.node,
                messageId: "reserved",
                data: {
                  name: property.name
                }
              });
            }
          }
        }
      })
    );
  }
};
