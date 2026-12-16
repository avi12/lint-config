import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import {
  directiveVisitor,
  reportArgument,
  reportModifiers,
  reportValue
} from "#template-lint/src/support/vue/template/directive-checks.js";
import { prevElementHasIf } from "#template-lint/src/support/vue/template/template-attributes.js";

/** eslint-plugin-vue's `vue/valid-v-else` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-else` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-else.html"
    },
    fixable: null,
    schema: [],
    messages: {
      missingVIf:
        "'v-else' directives require being preceded by the element which has a 'v-if' or 'v-else-if' directive.",
      withVIf: "'v-else' and 'v-if' directives can't exist on the same element. You may want 'v-else-if' directives.",
      withVElseIf: "'v-else' and 'v-else-if' directives can't exist on the same element.",
      unexpectedArgument: "'v-else' directives require no argument.",
      unexpectedModifier: "'v-else' directives require no modifier.",
      unexpectedValue: "'v-else' directives require no attribute value."
    }
  },
  create(context) {
    return directiveVisitor({
      context,
      name: "else",
      visit(node) {
        const element = node.parent.parent;
        if (!prevElementHasIf(element)) {
          context.report({
            node,
            messageId: "missingVIf"
          });
        }

        if (
          hasDirective({
            node: element,
            name: "if"
          })
        ) {
          context.report({
            node,
            messageId: "withVIf"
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
        reportValue({
          context,
          node
        });
      }
    });
  }
};
