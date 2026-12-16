import { findProperty, isStringLiteral } from "#template-lint/src/support/vue/ast/ast.js";
import { executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";

function renameKey({ fixer, property, newName }) {
  if (property.computed) {
    return isStringLiteral(property.key)
      ? fixer.replaceTextRange([property.key.range[0] + 1, property.key.range[1] - 1], newName)
      : null;
  }

  return property.shorthand
    ? fixer.insertTextBefore(property.key, `${newName}:`)
    : fixer.replaceText(property.key, newName);
}

const RENAMES = [
  {
    name: "destroyed",
    newName: "unmounted",
    messageId: "deprecatedDestroyed"
  },
  {
    name: "beforeDestroy",
    newName: "beforeUnmount",
    messageId: "deprecatedBeforeDestroy"
  }
];

/** eslint-plugin-vue's `vue/no-deprecated-destroyed-lifecycle`: `destroyed` and `beforeDestroy` hooks */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated `destroyed` and `beforeDestroy` lifecycle hooks (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: "code",
    schema: [],
    messages: {
      deprecatedDestroyed: "The `destroyed` lifecycle hook is deprecated. Use `unmounted` instead.",
      deprecatedBeforeDestroy: "The `beforeDestroy` lifecycle hook is deprecated. Use `beforeUnmount` instead."
    }
  },
  create(context) {
    return executeOnVue({
      context,
      callback(object) {
        for (const { name, newName, messageId } of RENAMES) {
          const property = findProperty({
            node: object,
            name
          });
          if (property) {
            context.report({
              node: property.key,
              messageId,
              fix: fixer =>
                renameKey({
                  fixer,
                  property,
                  newName
                })
            });
          }
        }
      }
    });
  }
};
