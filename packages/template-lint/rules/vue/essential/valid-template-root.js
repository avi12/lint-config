import { hasAttribute } from "#template-lint/src/support/vue/ast/ast.js";

/** eslint-plugin-vue's `vue/valid-template-root` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid template root",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-template-root.html"
    },
    fixable: null,
    schema: [],
    messages: {
      emptySrc: "The template root with 'src' attribute is required to be empty.",
      noChild: "The template requires child element."
    }
  },
  create(context) {
    const { sourceCode } = context;
    return {
      Program(program) {
        const element = program.templateBody;
        if (element == null) {
          return;
        }

        const hasSrc = hasAttribute({
          node: element,
          name: "src"
        });
        const rootElements = element.children.filter(child => sourceCode.getText(child).trim() !== "");
        const hasRootElements = rootElements.length > 0;
        if (hasSrc && hasRootElements) {
          for (const rootElement of rootElements) {
            context.report({
              node: rootElement,
              loc: rootElement.loc,
              messageId: "emptySrc"
            });
          }

          return;
        }

        if (!hasSrc && !hasRootElements) {
          context.report({
            node: element,
            loc: element.loc,
            messageId: "noChild"
          });
        }
      }
    };
  }
};
