import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { KEYCODE_TO_KEY } from "#template-lint/src/support/vue/data/keycode-to-key.js";

const MAX_DIGIT = 9;

/** eslint-plugin-vue's `vue/no-deprecated-v-on-number-modifiers` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated number (keycode) modifiers (in Vue.js 3.0.0+)"
    },
    fixable: "code",
    schema: [],
    messages: {
      numberModifierIsDeprecated:
        "'KeyboardEvent.keyCode' modifier on 'v-on' directive is deprecated. Using 'KeyboardEvent.key' instead."
    }
  },
  create(context) {
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='on'] > VDirectiveKey"(node) {
          const modifier = node.modifiers.find(candidate => Number.isSafeInteger(Number(candidate.name)));
          if (!modifier) {
            return;
          }

          const keyCode = Number(modifier.name);
          const isDigit = keyCode <= MAX_DIGIT && keyCode >= 0;
          if (isDigit) {
            return;
          }

          context.report({
            node: modifier,
            messageId: "numberModifierIsDeprecated",
            fix(fixer) {
              const key = KEYCODE_TO_KEY[keyCode];
              return key ? fixer.replaceText(modifier, key) : null;
            }
          });
        }
      }
    });
  }
};
