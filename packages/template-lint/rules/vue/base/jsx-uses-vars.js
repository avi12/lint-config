/** eslint-plugin-vue's `vue/jsx-uses-vars`: marks variables used as JSX tags as used */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "prevent variables used in JSX to be marked as unused",
      categories: ["base"]
    },
    schema: []
  },
  create(context) {
    return {
      JSXOpeningElement(node) {
        let name;
        if (node.name.type === "JSXIdentifier") {
          ({ name } = node.name);
        } else if (node.name.type === "JSXMemberExpression") {
          let parent = node.name.object;
          while (parent.type === "JSXMemberExpression") {
            parent = parent.object;
          }

          ({ name } = parent);
        } else {
          return;
        }

        context.sourceCode.markVariableAsUsed(name, node);
      }
    };
  }
};
