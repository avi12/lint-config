import { getStaticPropertyName, isThis, skipChainExpression } from "#template-lint/src/support/vue/ast/ast.js";
import { defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const EVENT_METHODS = new Set(["$on", "$off", "$once"]);

/** eslint-plugin-vue's `vue/no-deprecated-events-api`: `this.$on`, `$off` and `$once` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow using deprecated events api (in Vue.js 3.0.0+)",
      categories: ["vue3-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      noDeprecatedEventsApi:
        "The Events api `$on`, `$off` `$once` is deprecated. Using external library instead, for example mitt."
    }
  },
  create(context) {
    return defineVueVisitor({
      context,
      visitor: {
        "CallExpression > MemberExpression, CallExpression > ChainExpression > MemberExpression"(node) {
          const call = node.parent.type === "ChainExpression" ? node.parent.parent : node.parent;
          const isEventsCall =
            !call.optional &&
            skipChainExpression(call.callee) === node &&
            EVENT_METHODS.has(getStaticPropertyName(node) || "") &&
            isThis({
              node: node.object,
              context
            });
          if (isEventsCall) {
            context.report({
              node: node.property,
              messageId: "noDeprecatedEventsApi"
            });
          }
        }
      }
    });
  }
};
