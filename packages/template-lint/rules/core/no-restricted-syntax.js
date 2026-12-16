const DEFAULT_MESSAGE = "Using '{{selector}}' is not allowed.";

/** ESLint's `no-restricted-syntax`: each option is an esquery selector, alone or with the message to report */
export default {
  meta: {
    type: "suggestion",
    schema: {
      type: "array"
    },
    messages: {
      restrictedSyntax: "{{message}}"
    }
  },
  create(context) {
    const visitor = {};
    for (const option of context.options) {
      const { selector, message } =
        typeof option === "string"
          ? {
              selector: option,
              message: undefined
            }
          : option;
      visitor[selector] = node => {
        context.report({
          node,
          messageId: "restrictedSyntax",
          data: {
            message: (message ?? DEFAULT_MESSAGE).replace("{{selector}}", selector)
          }
        });
      };
    }

    return visitor;
  }
};
