import {
  getComponentEmitsFromDefineEmits,
  getComponentEmitsFromOptions
} from "#template-lint/src/support/vue/component/component-definitions.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const FALSY_NAMES = new Set(["undefined", "NaN"]);

function isFalsy(node) {
  if (node.type === "Literal") {
    if (node.bigint) {
      return node.bigint === "0";
    }

    if (!node.value) {
      return true;
    }
  }

  return node.type === "Identifier" && FALSY_NAMES.has(node.name);
}

/** eslint-plugin-vue's `vue/return-in-emits-validator`: an emits validator that never returns true */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce that a return statement is present in emits validator",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      expectedTrue: 'Expected to return a true value in "{{name}}" emits validator.',
      expectedBoolean: 'Expected to return a boolean value in "{{name}}" emits validator.'
    }
  },
  create(context) {
    const emitsValidators = [];
    let scopeStack = null;
    function processEmits(emits) {
      for (const emit of emits) {
        const isValidator =
          emit.type === "object" &&
          (emit.value?.type === "FunctionExpression" || emit.value?.type === "ArrowFunctionExpression");
        if (isValidator) {
          emitsValidators.push(emit);
        }
      }
    }

    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefineEmitsEnter(node) {
            processEmits(
              getComponentEmitsFromDefineEmits({
                context,
                node
              })
            );
          }
        }
      }),
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(object) {
            processEmits(getComponentEmitsFromOptions(object));
          }
        }
      }),
      {
        ":function"(node) {
          scopeStack = {
            upper: scopeStack,
            hasReturnValue: false,
            canReturnTrue: false
          };

          if (node.type === "ArrowFunctionExpression" && node.expression) {
            scopeStack.hasReturnValue = true;
            scopeStack.canReturnTrue = !isFalsy(node.body);
          }
        },
        ReturnStatement(node) {
          if (!scopeStack || !node.argument) {
            return;
          }

          scopeStack.hasReturnValue = true;

          if (!isFalsy(node.argument)) {
            scopeStack.canReturnTrue = true;
          }
        },
        ":function:exit"(node) {
          const emit = scopeStack?.canReturnTrue ? null : emitsValidators.find(validator => validator.value === node);
          if (emit) {
            context.report({
              node,
              messageId: scopeStack.hasReturnValue ? "expectedTrue" : "expectedBoolean",
              data: {
                name: emit.emitName || "Unknown"
              }
            });
          }

          scopeStack &&= scopeStack.upper;
        }
      }
    );
  }
};
