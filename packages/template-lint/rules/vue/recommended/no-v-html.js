import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/no-v-html` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow use of v-html to prevent XSS attack",
      categories: ["vue3-recommended", "vue2-recommended"],
      url: "https://eslint.vuejs.org/rules/no-v-html.html"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          ignorePattern: {
            type: "string"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unexpected: "'v-html' directive can lead to XSS attack."
    }
  },
  create(context) {
    const ignorePattern = context.options[0]?.ignorePattern;
    const ignoreRegExp = ignorePattern ? new RegExp(ignorePattern, "u") : null;
    function shouldIgnore(expression) {
      if (!ignoreRegExp || !expression) {
        return false;
      }

      const text = expression.type === "Identifier" ? expression.name : context.sourceCode.getText(expression);
      return ignoreRegExp.test(text);
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='html']"(node) {
          if (shouldIgnore(node.value?.expression)) {
            return;
          }

          context.report({
            node,
            loc: node.loc,
            messageId: "unexpected"
          });
        }
      }
    });
  }
};
