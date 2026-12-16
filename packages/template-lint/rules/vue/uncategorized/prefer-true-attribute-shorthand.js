import { toRegExpGroupMatcher } from "#template-lint/src/support/vue/ast/regexp.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

function getAttributeName(node) {
  if (!node.directive) {
    return node.key.rawName;
  }

  const isBindOrModel = node.key.name.name === "bind" || node.key.name.name === "model";
  return isBindOrModel && node.key.argument?.type === "VIdentifier" ? node.key.argument.rawName : null;
}

function shouldConvertToLongForm({ node, isExcepted, option }) {
  return !node.directive && !node.value && (option === "always" ? isExcepted : !isExcepted);
}

function shouldConvertToShortForm({ node, isExcepted, option }) {
  return (
    node.directive &&
    node.value?.expression?.type === "Literal" &&
    node.value.expression.value === true &&
    Boolean(node.key.argument) &&
    (option === "always" ? !isExcepted : isExcepted)
  );
}

/** eslint-plugin-vue's `vue/prefer-true-attribute-shorthand`: `:prop="true"` versus `prop` (suggestions only) */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "require shorthand form attribute when `v-bind` value is `true`"
    },
    fixable: null,
    hasSuggestions: true,
    schema: [
      { enum: ["always", "never"] },
      {
        type: "object",
        properties: {
          except: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      expectShort: "Boolean prop with 'true' value should be written in shorthand form.",
      expectLong: "Boolean prop with 'true' value should be written in long form.",
      rewriteIntoShort: "Rewrite this prop into shorthand form.",
      rewriteIntoLongVueProp: "Rewrite this prop into long-form Vue component prop.",
      rewriteIntoLongHtmlAttr: "Rewrite this prop into long-form HTML attribute."
    }
  },
  create(context) {
    const option = context.options[0] || "always";
    const exceptMatcher = toRegExpGroupMatcher(context.options[1]?.except);
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VAttribute(node) {
          if (!isCustomComponent({ node: node.parent.parent })) {
            return;
          }

          const name = getAttributeName(node);
          if (name === null) {
            return;
          }

          const check = {
            node,
            isExcepted: exceptMatcher(name),
            option
          };
          if (shouldConvertToLongForm(check)) {
            const { rawName } = node.key;
            context.report({
              node,
              messageId: "expectLong",
              suggest: [
                {
                  messageId: "rewriteIntoLongVueProp",
                  fix: fixer => fixer.replaceText(node, `:${rawName}="true"`)
                },
                {
                  messageId: "rewriteIntoLongHtmlAttr",
                  fix: fixer => fixer.replaceText(node, `${rawName}="${rawName}"`)
                }
              ]
            });
            return;
          }

          const { argument } = node.key;
          const canShorten = shouldConvertToShortForm(check) && argument?.type === "VIdentifier";
          if (canShorten) {
            context.report({
              node,
              messageId: "expectShort",
              suggest: [
                {
                  messageId: "rewriteIntoShort",
                  fix: fixer => fixer.replaceText(node, argument.rawName)
                }
              ]
            });
          }
        }
      }
    });
  }
};
