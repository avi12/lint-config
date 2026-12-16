import { findProperty, getStringLiteralValue, isStringLiteral } from "#template-lint/src/support/vue/ast/ast.js";
import { getChecker, getExactConverter } from "#template-lint/src/support/vue/ast/casing.js";
import { executeOnCallVueComponent } from "#template-lint/src/support/vue/component/component-executors.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const ALLOWED_CASE_OPTIONS = ["PascalCase", "kebab-case"];

/** eslint-plugin-vue's `vue/component-definition-name-casing` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce specific casing for component definition name",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/component-definition-name-casing.html"
    },
    fixable: "code",
    schema: [
      {
        enum: ALLOWED_CASE_OPTIONS
      }
    ],
    messages: {
      incorrectCase: 'Property name "{{value}}" is not {{caseType}}.'
    }
  },
  create(context) {
    const [option] = context.options;
    const caseType = ALLOWED_CASE_OPTIONS.includes(option) ? option : "PascalCase";
    function convertName(node) {
      const value = getStringLiteralValue({ node });
      if (value === null || getChecker(caseType)(value)) {
        return;
      }

      context.report({
        node,
        messageId: "incorrectCase",
        data: {
          value,
          caseType
        },
        fix: fixer => fixer.replaceTextRange([node.range[0] + 1, node.range[1] - 1], getExactConverter(caseType)(value))
      });
    }

    function convertNameProperty(objectNode) {
      const nameNode = findProperty({
        node: objectNode,
        name: "name"
      });
      if (nameNode && isStringLiteral(nameNode.value)) {
        convertName(nameNode.value);
      }
    }

    return compositingVisitors(
      executeOnCallVueComponent(node => {
        const [argument] = node.arguments;
        const isNamedRegistration = node.arguments.length === 2 && isStringLiteral(argument);
        if (isNamedRegistration) {
          convertName(argument);
        }
      }),
      executeOnVue({
        context,
        callback: objectNode => convertNameProperty(objectNode)
      }),
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefineOptionsEnter(node) {
            const [define] = node.arguments;
            if (define?.type === "ObjectExpression") {
              convertNameProperty(define);
            }
          }
        }
      })
    );
  }
};
