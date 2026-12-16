import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const LONGFORM_PREFIX_LENGTH = "v-on:".length;

/** eslint-plugin-vue's `vue/v-on-style` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce `v-on` directive style",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/v-on-style.html"
    },
    fixable: "code",
    schema: [
      {
        enum: ["shorthand", "longform"]
      }
    ],
    messages: {
      expectedShorthand: "Expected '@' instead of 'v-on:'.",
      expectedLonghand: "Expected 'v-on:' instead of '@'."
    }
  },
  create(context) {
    const shouldPreferShorthand = context.options[0] !== "longform";
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='on'][key.argument!=null]"(node) {
          const isShorthand = node.key.name.rawName === "@";
          if (isShorthand === shouldPreferShorthand) {
            return;
          }

          const [start] = node.range;
          context.report({
            node,
            loc: node.loc,
            messageId: shouldPreferShorthand ? "expectedShorthand" : "expectedLonghand",
            fix: fixer =>
              shouldPreferShorthand
                ? fixer.replaceTextRange([start, start + LONGFORM_PREFIX_LENGTH], "@")
                : fixer.replaceTextRange([start, start + 1], "v-on:")
          });
        }
      }
    });
  }
};
