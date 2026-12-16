import { kebabCase } from "#template-lint/src/support/vue/ast/casing.js";
import { getComponentPropsFromOptions } from "#template-lint/src/support/vue/component/component-definitions.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const RESERVED = {
  3: ["key", "ref"],
  2: ["key", "ref", "is", "slot", "slot-scope", "slotScope", "class", "style"]
};
const VUE_VERSIONS = [2, 3];
const [, DEFAULT_VUE_VERSION] = VUE_VERSIONS;

/** eslint-plugin-vue's `vue/no-reserved-props`: props named like attributes Vue reserves */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow reserved names in props",
      categories: ["vue3-essential", "vue2-essential"],
      defaultOptions: {
        vue2: [{ vueVersion: 2 }]
      }
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          vueVersion: {
            enum: VUE_VERSIONS
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      reserved: "'{{propName}}' is a reserved attribute and cannot be used as props."
    }
  },
  create(context) {
    const reserved = new Set(RESERVED[context.options[0]?.vueVersion || DEFAULT_VUE_VERSION]);
    function processProps(props) {
      for (const prop of props) {
        if (prop.propName !== null && prop.propName !== undefined && reserved.has(prop.propName)) {
          context.report({
            node: prop.node,
            messageId: "reserved",
            data: {
              propName: kebabCase(prop.propName)
            }
          });
        }
      }
    }

    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(_node, props) {
            processProps(props);
          }
        }
      }),
      executeOnVue({
        context,
        callback(object) {
          processProps(getComponentPropsFromOptions(object));
        }
      })
    );
  }
};
