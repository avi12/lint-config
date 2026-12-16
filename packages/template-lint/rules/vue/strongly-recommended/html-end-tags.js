import { hasInvalidEOF } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { VOID_ELEMENT_NAMES } from "#template-lint/src/support/vue/data/element-names.js";

/** eslint-plugin-vue's `vue/html-end-tags` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce end tag style",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/html-end-tags.html"
    },
    fixable: "code",
    schema: [],
    messages: {
      missingEndTag: "'<{{name}}>' should have end tag."
    }
  },
  create(context) {
    let isInvalidEOF = false;
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          const { name } = node;
          const isMissingEndTag =
            !isInvalidEOF && !VOID_ELEMENT_NAMES.has(name) && !node.endTag && !node.startTag.selfClosing;
          if (!isMissingEndTag) {
            return;
          }

          context.report({
            node: node.startTag,
            loc: node.startTag.loc,
            messageId: "missingEndTag",
            data: {
              name
            },
            fix: fixer => fixer.insertTextAfter(node, `</${name}>`)
          });
        }
      },
      scriptVisitor: {
        Program(node) {
          isInvalidEOF = hasInvalidEOF(node);
        }
      }
    });
  }
};
