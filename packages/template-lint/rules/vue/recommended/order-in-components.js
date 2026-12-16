import { AST } from "vue-eslint-parser";

import { getStaticPropertyName, isProperty } from "#template-lint/src/support/vue/ast/ast.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const DEFAULT_ORDER = [
  "el",
  "name",
  "key",
  "parent",
  "functional",
  ["delimiters", "comments"],
  ["components", "directives", "filters"],
  "extends",
  "mixins",
  ["provide", "inject"],
  "ROUTER_GUARDS",
  "layout",
  "middleware",
  "validate",
  "scrollToTop",
  "transition",
  "loading",
  "inheritAttrs",
  "model",
  ["props", "propsData"],
  "emits",
  "slots",
  "expose",
  "setup",
  "asyncData",
  "data",
  "fetch",
  "head",
  "computed",
  "watch",
  "watchQuery",
  "LIFECYCLE_HOOKS",
  "methods",
  ["template", "render"],
  "renderError"
];
const GROUPS = {
  LIFECYCLE_HOOKS: [
    "beforeCreate",
    "created",
    "beforeMount",
    "mounted",
    "beforeUpdate",
    "updated",
    "activated",
    "deactivated",
    "beforeUnmount",
    "unmounted",
    "beforeDestroy",
    "destroyed",
    "renderTracked",
    "renderTriggered",
    "errorCaptured"
  ],
  ROUTER_GUARDS: ["beforeRouteEnter", "beforeRouteUpdate", "beforeRouteLeave"]
};
const ALL_BINARY_OPERATORS = new Set([
  "+",
  "-",
  "*",
  "/",
  "%",
  "**",
  "&",
  "|",
  "^",
  "~",
  "<<",
  ">>",
  ">>>",
  "==",
  "!=",
  "===",
  "!==",
  ">",
  ">=",
  "<",
  "<=",
  "in",
  "instanceof"
]);
const LOGICAL_OPERATORS = new Set(["&&", "||", "??"]);
const UNARY_OPERATORS = new Set(["!", "~", "+", "-", "typeof"]);
const NO_SIDE_EFFECT_NODE_TYPES = new Set([
  "FunctionExpression",
  "Identifier",
  "Literal",
  "ArrowFunctionExpression",
  "TemplateElement",
  "TSAsExpression"
]);
const PURE_CONTAINER_TYPES = new Set([
  "Property",
  "ObjectExpression",
  "ArrayExpression",
  "MemberExpression",
  "ConditionalExpression",
  "SpreadElement",
  "TemplateLiteral",
  "ChainExpression"
]);

function getOrderMap(order) {
  const orderMap = new Map();
  for (const [i, property] of order.entries()) {
    for (const name of Array.isArray(property) ? property : [property]) {
      orderMap.set(name, i);
    }
  }

  return orderMap;
}

function isComma(token) {
  return token.type === "Punctuator" && token.value === ",";
}

function isPureNode(node) {
  return (
    PURE_CONTAINER_TYPES.has(node.type) ||
    (node.type === "UnaryExpression" && UNARY_OPERATORS.has(node.operator)) ||
    (node.type === "BinaryExpression" && ALL_BINARY_OPERATORS.has(node.operator)) ||
    (node.type === "LogicalExpression" && LOGICAL_OPERATORS.has(node.operator))
  );
}

function isNotSideEffectsNode({ node, visitorKeys }) {
  let isValidOrder = true;
  let skipNode = null;
  AST.traverseNodes(node, {
    visitorKeys,
    enterNode(child) {
      if (!isValidOrder || skipNode) {
        return;
      }

      if (NO_SIDE_EFFECT_NODE_TYPES.has(child.type)) {
        skipNode = child;
      } else if (!isPureNode(child)) {
        isValidOrder = false;
      }
    },
    leaveNode(child) {
      if (skipNode === child) {
        skipNode = null;
      }
    }
  });
  return isValidOrder;
}

/** eslint-plugin-vue's `vue/order-in-components` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce order of properties in components",
      categories: ["vue3-recommended", "vue2-recommended"],
      url: "https://eslint.vuejs.org/rules/order-in-components.html"
    },
    fixable: "code",
    hasSuggestions: true,
    schema: [
      {
        type: "object",
        properties: {
          order: {
            type: "array",
            items: {
              oneOf: [
                {
                  type: "string"
                },
                {
                  type: "array",
                  items: {
                    type: "string"
                  }
                }
              ]
            }
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      order: 'The "{{name}}" property should be above the "{{firstUnorderedPropertyName}}" property on line {{line}}.',
      reorderWithSideEffects:
        'Manually move "{{name}}" property above "{{firstUnorderedPropertyName}}" property on line {{line}} (might break side effects).'
    }
  },
  create(context) {
    const order = context.options[0]?.order ?? DEFAULT_ORDER;
    const orderMap = getOrderMap(order.map(property => (typeof property === "string" && GROUPS[property]) || property));
    const { sourceCode } = context;
    function getOrderPosition(name) {
      return orderMap.get(name) ?? -1;
    }

    function* handleFix({ fixer, propertyNode, unorderedPropertyNode }) {
      const afterComma = sourceCode.getTokenAfter(propertyNode);
      const hasAfterComma = isComma(afterComma);
      const beforeComma = sourceCode.getTokenBefore(propertyNode);
      const codeStart = beforeComma.range[1];
      const codeEnd = (hasAfterComma ? afterComma : propertyNode).range[1];
      const removeStart = hasAfterComma ? codeStart : beforeComma.range[0];
      yield fixer.removeRange([removeStart, codeEnd]);
      const propertyCode = sourceCode.text.slice(codeStart, codeEnd) + (hasAfterComma ? "" : ",");
      yield fixer.insertTextAfter(sourceCode.getTokenBefore(unorderedPropertyNode), propertyCode);
    }

    function firstUnorderedOf({ properties, i, position }) {
      const [first] = properties
        .slice(0, i)
        .filter(candidate => getOrderPosition(candidate.name) > position)
        .toSorted((left, right) => (getOrderPosition(left.name) > getOrderPosition(right.name) ? 1 : -1));
      return first;
    }

    function checkOrder(propertiesNodes) {
      const properties = propertiesNodes.filter(isProperty).map(property => ({
        node: property,
        name: getStaticPropertyName(property) || (property.key.type === "Identifier" && property.key.name) || ""
      }));
      for (const [i, property] of properties.entries()) {
        const position = getOrderPosition(property.name);
        if (position < 0) {
          continue;
        }

        const firstUnordered = firstUnorderedOf({
          properties,
          i,
          position
        });
        if (!firstUnordered) {
          continue;
        }

        const line = firstUnordered.node.loc.start.line;
        const propertyNode = property.node;
        const unorderedPropertyNode = firstUnordered.node;
        const hasSideEffectsPossibility = propertiesNodes
          .slice(propertiesNodes.indexOf(unorderedPropertyNode), propertiesNodes.indexOf(propertyNode) + 1)
          .some(
            node =>
              !isNotSideEffectsNode({
                node,
                visitorKeys: sourceCode.visitorKeys
              })
          );
        const data = {
          name: property.name,
          firstUnorderedPropertyName: firstUnordered.name,
          line
        };
        function fix(fixer) {
          return handleFix({
            fixer,
            propertyNode,
            unorderedPropertyNode
          });
        }
        context.report({
          node: propertyNode,
          messageId: "order",
          data,
          fix: hasSideEffectsPossibility ? undefined : fix,
          suggest: hasSideEffectsPossibility
            ? [
                {
                  messageId: "reorderWithSideEffects",
                  data,
                  fix
                }
              ]
            : undefined
        });
      }
    }

    return compositingVisitors(
      executeOnVue({
        context,
        callback: objectNode => checkOrder(objectNode.properties)
      }),
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefineOptionsEnter(node) {
            const [define] = node.arguments;
            if (define?.type === "ObjectExpression") {
              checkOrder(define.properties);
            }
          }
        }
      })
    );
  }
};
