import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

/** eslint-plugin-vue's `vue/require-v-for-key`: an element repeated by `v-for` without `v-bind:key` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "require `v-bind:key` with `v-for` directives",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      requireKey: "Elements in iteration expect to have 'v-bind:key' directives."
    }
  },
  create(context) {
    function checkKey(element) {
      if (
        hasDirective({
          node: element,
          name: "bind",
          argument: "key"
        })
      ) {
        return;
      }

      const isWrapper = element.name === "template" || element.name === "slot";
      if (isWrapper) {
        for (const child of element.children) {
          if (child.type === "VElement") {
            checkKey(child);
          }
        }

        return;
      }

      if (!isCustomComponent({ node: element })) {
        context.report({
          node: element.startTag,
          loc: element.startTag.loc,
          messageId: "requireKey"
        });
      }
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='for']"(node) {
          checkKey(node.parent.parent);
        }
      }
    });
  }
};
