import { getChecker } from "#template-lint/src/support/vue/ast/casing.js";
import { toRegExpGroupMatcher } from "#template-lint/src/support/vue/ast/regexp.js";
import { getComponentPropsFromOptions } from "#template-lint/src/support/vue/component/component-definitions.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const ALLOWED_CASE_OPTIONS = ["camelCase", "snake_case"];

/** eslint-plugin-vue's `vue/prop-name-casing` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce specific casing for the Prop name in Vue components",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/prop-name-casing.html"
    },
    fixable: null,
    schema: [
      {
        enum: ALLOWED_CASE_OPTIONS
      },
      {
        type: "object",
        properties: {
          ignoreProps: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      invalidCase: 'Prop "{{name}}" is not in {{caseType}}.'
    }
  },
  create(context) {
    const [option, settings] = context.options;
    const isIgnoredProp = toRegExpGroupMatcher(settings?.ignoreProps);
    const caseType = ALLOWED_CASE_OPTIONS.includes(option) ? option : "camelCase";
    const checker = getChecker(caseType);
    function processProps(props) {
      for (const { propName, node } of props) {
        const isInvalid = propName !== null && propName !== undefined && !checker(propName) && !isIgnoredProp(propName);
        if (!isInvalid) {
          continue;
        }

        context.report({
          node,
          messageId: "invalidCase",
          data: {
            name: propName,
            caseType
          }
        });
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
        callback: objectNode => processProps(getComponentPropsFromOptions(objectNode))
      })
    );
  }
};
