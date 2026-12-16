import { executeOnVueComponent } from "#template-lint/src/support/vue/component/component-executors.js";
import { getVueComponentDefinitionType } from "#template-lint/src/support/vue/component/visitors.js";

/** eslint-plugin-vue's `vue/one-component-per-file` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce that each component should be in its own file",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/one-component-per-file.html"
    },
    fixable: null,
    schema: [],
    messages: {
      tooManyComponents: "There is more than one component in this file."
    }
  },
  create(context) {
    const components = [];
    return {
      ...executeOnVueComponent({
        context,
        callback(node, type) {
          const isMixin =
            type === "definition" &&
            getVueComponentDefinitionType({
              context,
              node
            }) === "mixin";
          if (!isMixin) {
            components.push(node);
          }
        }
      }),
      "Program:exit"() {
        if (components.length <= 1) {
          return;
        }

        for (const node of components) {
          context.report({
            node,
            messageId: "tooManyComponents"
          });
        }
      }
    };
  }
};
