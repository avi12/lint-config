import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import {
  directiveVisitor,
  reportArgument,
  reportMissingValue,
  reportModifiers
} from "#template-lint/src/support/vue/template/directive-checks.js";
import { prevElementHasIf } from "#template-lint/src/support/vue/template/template-attributes.js";

/** eslint-plugin-vue's `vue/valid-v-else-if` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-else-if` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-else-if.html"
    },
    fixable: null,
    schema: [],
    messages: {
      missingVIf:
        "'v-else-if' directives require being preceded by the element which has a 'v-if' or 'v-else-if' directive.",
      withVIf: "'v-else-if' and 'v-if' directives can't exist on the same element.",
      withVElse: "'v-else-if' and 'v-else' directives can't exist on the same element.",
      unexpectedArgument: "'v-else-if' directives require no argument.",
      unexpectedModifier: "'v-else-if' directives require no modifier.",
      expectedValue: "'v-else-if' directives require that attribute value."
    }
  },
  create(context) {
    return directiveVisitor({
      context,
      name: "else-if",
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
            name: "else"
          })
        ) {
          context.report({
            node,
            messageId: "withVElse"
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
