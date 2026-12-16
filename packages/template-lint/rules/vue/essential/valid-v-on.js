import { KEY_ALIASES } from "#template-lint/src/support/vue/data/key-aliases.js";
import { directiveVisitor } from "#template-lint/src/support/vue/template/directive-checks.js";
import { isEmptyValueDirective } from "#template-lint/src/support/vue/template/template-attributes.js";

const VALID_MODIFIERS = new Set([
  "stop",
  "prevent",
  "capture",
  "self",
  "ctrl",
  "shift",
  "alt",
  "meta",
  "native",
  "once",
  "left",
  "right",
  "middle",
  "passive",
  "esc",
  "tab",
  "enter",
  "space",
  "up",
  "down",
  "delete",
  "exact"
]);
const VERB_MODIFIERS = new Set(["stop", "prevent"]);
const DECIMAL_RADIX = 10;
const WORD_ONLY = /^\w+$/u;

function isValidModifier({ modifier, customModifiers }) {
  return (
    VALID_MODIFIERS.has(modifier) ||
    Number.isSafeInteger(Number.parseInt(modifier, DECIMAL_RADIX)) ||
    [...modifier].length === 1 ||
    KEY_ALIASES.has(modifier) ||
    customModifiers.has(modifier)
  );
}

function isQuoted(text) {
  return (text[0] === '"' || text[0] === "'") && text[0] === text.at(-1);
}

/** eslint-plugin-vue's `vue/valid-v-on` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-on` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-on.html"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          modifiers: {
            type: "array",
            items: {
              type: "string"
            }
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unsupportedModifier: "'v-on' directives don't support the modifier '{{modifier}}'.",
      avoidKeyword: 'Avoid using JavaScript keyword as "v-on" value: {{value}}.',
      expectedValueOrVerb: "'v-on' directives require a value or verb modifier (like 'stop' or 'prevent')."
    }
  },
  create(context) {
    const options = context.options[0] || {};
    const customModifiers = new Set(options.modifiers || []);
    const { sourceCode } = context;
    return directiveVisitor({
      context,
      name: "on",
      visit(node) {
        for (const modifier of node.key.modifiers) {
          if (
            !isValidModifier({
              modifier: modifier.name,
              customModifiers
            })
          ) {
            context.report({
              node: modifier,
              messageId: "unsupportedModifier",
              data: {
                modifier: modifier.name
              }
            });
          }
        }

        const hasExpression = Boolean(node.value?.expression);
        const hasVerb = node.key.modifiers.some(modifier => VERB_MODIFIERS.has(modifier.name));
        if (hasExpression || hasVerb) {
          return;
        }

        if (
          !node.value ||
          isEmptyValueDirective({
            node,
            context
          })
        ) {
          context.report({
            node,
            messageId: "expectedValueOrVerb"
          });
          return;
        }

        const valueText = sourceCode.getText(node.value);
        const innerText = isQuoted(valueText) ? valueText.slice(1, -1) : valueText;
        if (WORD_ONLY.test(innerText)) {
          context.report({
            node: node.value,
            messageId: "avoidKeyword",
            data: {
              value: valueText
            }
          });
        }
      }
    });
  }
};
