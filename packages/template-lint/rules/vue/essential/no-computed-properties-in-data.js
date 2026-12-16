import { findProperty, getStaticPropertyName, isThis } from "#template-lint/src/support/vue/ast/ast.js";
import { iterateProperties } from "#template-lint/src/support/vue/component/component-options.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const COMPUTED_GROUP = new Set(["computed"]);

/** eslint-plugin-vue's `vue/no-computed-properties-in-data` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow accessing computed properties in `data`"
    },
    fixable: null,
    schema: [],
    messages: {
      cannotBeUsed: "The computed property cannot be used in `data()` because it is before initialization."
    }
  },
  create(context) {
    const contextMap = new Map();
    let scopeStack = null;
    return compositingVisitors(
      {
        ":function"(node) {
          scopeStack = {
            upper: scopeStack,
            node
          };
        },
        ":function:exit"() {
          scopeStack &&= scopeStack.upper;
        }
      },
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(node) {
            const dataProperty = findProperty({
              node,
              name: "data"
            });
            const isDataFunction =
              dataProperty &&
              (dataProperty.value.type === "FunctionExpression" ||
                dataProperty.value.type === "ArrowFunctionExpression");
            if (!isDataFunction) {
              return;
            }

            const computedNames = new Set();
            for (const computed of iterateProperties({
              node,
              groups: COMPUTED_GROUP
            })) {
              computedNames.add(computed.name);
            }

            contextMap.set(node, {
              data: dataProperty.value,
              computedNames
            });
          },
          MemberExpression(node, vueData) {
            const isThisAccess =
              Boolean(scopeStack) &&
              isThis({
                node: node.object,
                context
              });
            if (!isThisAccess) {
              return;
            }

            const dataContext = contextMap.get(vueData.node);
            if (!dataContext || dataContext.data !== scopeStack.node) {
              return;
            }

            const name = getStaticPropertyName(node);
            if (!name || !dataContext.computedNames.has(name)) {
              return;
            }

            context.report({
              node,
              messageId: "cannotBeUsed"
            });
          }
        }
      })
    );
  }
};
