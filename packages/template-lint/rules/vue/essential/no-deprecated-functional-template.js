import { getAttribute } from "#template-lint/src/support/vue/ast/ast.js";

/** eslint-plugin-vue's `vue/no-deprecated-functional-template`: `<template functional>` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated the `functional` template (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "The `functional` template are deprecated."
    }
  },
  create(context) {
    return {
      Program(program) {
        const element = program.templateBody;
        if (!element) {
          return;
        }

        const functional = getAttribute({
          node: element,
          name: "functional"
        });
        if (functional) {
          context.report({
            node: functional,
            messageId: "unexpected"
          });
        }
      }
    };
  }
};
