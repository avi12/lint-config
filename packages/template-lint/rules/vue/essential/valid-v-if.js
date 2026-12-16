import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import {
  directiveVisitor,
  reportArgument,
  reportMissingValue,
  reportModifiers
} from "#template-lint/src/support/vue/template/directive-checks.js";

/** eslint-plugin-vue's `vue/valid-v-if` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-if` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-if.html"
    },
    fixable: null,
    schema: [],
    messages: {
      withVElse: "'v-if' and 'v-else' directives can't exist on the same element. You may want 'v-else-if' directives.",
      withVElseIf: "'v-if' and 'v-else-if' directives can't exist on the same element.",
      unexpectedArgument: "'v-if' directives require no argument.",
      unexpectedModifier: "'v-if' directives require no modifier.",
      expectedValue: "'v-if' directives require that attribute value."
    }
  },
  create(context) {
    return directiveVisitor({
      context,
      name: "if",
      visit(node) {
        const element = node.parent.parent;
        if (
          hasDirective({
            node: element,
            name: "else"
          })
        ) {
          context.report({
            node,
            messageId: "withVElse"
          });
        }

        if (
          hasDirective({
            node: element,
            name: "else-if"
          })
        ) {
          context.report({
            node,
            messageId: "withVElseIf"
          });
        }

        reportArgument({
          context,
          node
        });
        reportModifiers({
          context,
          node
        });
        reportMissingValue({
          context,
          node
        });
      }
    });
  }
};
