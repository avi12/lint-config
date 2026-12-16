import { skipTSAsExpression } from "#template-lint/src/support/vue/ast/ast.js";
import { getVueObjectType } from "#template-lint/src/support/vue/component/visitors.js";

const COMPONENT_TYPES = new Set(["mark", "export", "definition"]);

/** Calls `callback` on every Vue component object (not `new Vue` instances), on exit */
export function executeOnVueComponent({ context, callback }) {
  return {
    "ObjectExpression:exit"(node) {
      const type = getVueObjectType({
        context,
        node
      });
      if (type && COMPONENT_TYPES.has(type)) {
        callback(node, type);
      }
    }
  };
}

/** Calls `callback` on every `<identifier>.component(...)` call with arguments */
export function executeOnCallVueComponent(callback) {
  return {
    "CallExpression > MemberExpression > Identifier[name='component']"(node) {
      const callExpression = node.parent.parent;
      const { callee } = callExpression;
      if (callee.type !== "MemberExpression") {
        return;
      }

      const isComponentCall =
        skipTSAsExpression(callee.object).type === "Identifier" &&
        callee.property === node &&
        callExpression.arguments.length > 0;
      if (isComponentCall) {
        callback(callExpression);
      }
    }
  };
}
