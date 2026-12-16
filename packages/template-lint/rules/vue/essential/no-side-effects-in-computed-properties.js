import { findVariable } from "@eslint-community/eslint-utils";

import { getScope, isInRange, isThis } from "#template-lint/src/support/vue/ast/ast.js";
import {
  findMutating,
  getComputedProperties,
  getGetterBodyFromComputedFunction
} from "#template-lint/src/support/vue/component/component-options.js";
import { iterateVueCalls } from "#template-lint/src/support/vue/component/composition-api-references.js";
import {
  compositingVisitors,
  defineVueVisitor,
  getScriptSetupElement
} from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const UNTRACKED_DEFINITION_TYPES = new Set(["ImplicitGlobalVariable", "TDZ", "ImportBinding"]);

/** eslint-plugin-vue's `vue/no-side-effects-in-computed-properties`: mutations inside computed getters */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow side effects in computed properties",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedSideEffectInFunction: "Unexpected side effect in computed function.",
      unexpectedSideEffectInProperty: 'Unexpected side effect in "{{key}}" computed property.'
    }
  },
  create(context) {
    const computedPropertiesMap = new Map();
    const computedCallNodes = [];
    const setupRanges = [];
    let scopeStack = null;

    function findInvalidPropertyMutation({ node, isThisNode }) {
      const member = node.parent;
      const isVue = node.type === "Identifier" && node.name === "Vue";
      const isSetCall =
        member.parent.type === "CallExpression" &&
        member.property.type === "Identifier" &&
        ((isThisNode && member.property.name === "$set") || (isVue && member.property.name === "set"));
      if (isSetCall) {
        return { node: member.property };
      }

      return isThisNode && findMutating(member);
    }

    function checkComputedProperty({ node, computedProperty }) {
      if (node.parent.object !== node) {
        return;
      }

      const invalid = findInvalidPropertyMutation({
        node,
        isThisNode: isThis({
          node,
          context
        })
      });
      if (invalid) {
        context.report({
          node: invalid.node,
          messageId: "unexpectedSideEffectInProperty",
          data: {
            key: computedProperty.key || "Unknown"
          }
        });
      }
    }

    function checkComputedFunction({ node, computedFunction }) {
      if (node.parent.object !== node) {
        return;
      }

      const variable = findVariable(
        getScope({
          context,
          currentNode: node
        }),
        node
      );
      if (!variable || variable.defs.length !== 1) {
        return;
      }

      const [definition] = variable.defs;
      const isOuterSetupVariable =
        !UNTRACKED_DEFINITION_TYPES.has(definition.type) &&
        setupRanges.some(range =>
          isInRange({
            rangeOrNode: range,
            target: definition.node
          })
        ) &&
        !isInRange({
          rangeOrNode: computedFunction,
          target: definition.node
        });
      if (!isOuterSetupVariable) {
        return;
      }

      const invalid = findMutating(node);
      if (invalid) {
        context.report({
          node: invalid.node,
          messageId: "unexpectedSideEffectInFunction"
        });
      }
    }

    const nodeVisitor = {
      ":function"(node) {
        scopeStack = {
          upper: scopeStack,
          body: node.body
        };
      },
      ":function:exit"() {
        scopeStack &&= scopeStack.upper;
      },
      "MemberExpression > :matches(Identifier, ThisExpression)"(node, info) {
        if (!scopeStack) {
          return;
        }

        const targetBody = scopeStack.body;
        const computedProperties = info ? (computedPropertiesMap.get(info.node) ?? []) : [];
        const computedProperty = computedProperties.find(
          property =>
            property.value &&
            isInRange({
              rangeOrNode: property.value,
              target: node
            }) &&
            targetBody === property.value
        );
        if (computedProperty) {
          checkComputedProperty({
            node,
            computedProperty
          });
          return;
        }

        if (node.type === "ThisExpression") {
          return;
        }

        const computedFunction = computedCallNodes.find(
          call =>
            isInRange({
              rangeOrNode: call,
              target: node
            }) && targetBody === call.body
        );
        if (computedFunction) {
          checkComputedFunction({
            node,
            computedFunction
          });
        }
      }
    };

    const scriptSetupNode = getScriptSetupElement(context);
    if (scriptSetupNode) {
      setupRanges.push(scriptSetupNode.range);
    }

    const componentVisitor = scriptSetupNode
      ? defineScriptSetupVisitor({
          context,
          visitor: nodeVisitor
        })
      : defineVueVisitor({
          context,
          visitor: {
            onVueObjectEnter(node) {
              computedPropertiesMap.set(node, getComputedProperties(node));
            },
            onSetupFunctionEnter(node) {
              setupRanges.push(node.body.range);
            },
            ...nodeVisitor
          }
        });
    return compositingVisitors(
      {
        Program() {
          for (const { node } of iterateVueCalls({
            context,
            names: ["computed"]
          })) {
            const getter = node.type === "CallExpression" ? getGetterBodyFromComputedFunction(node) : null;
            if (getter) {
              computedCallNodes.push(getter);
            }
          }
        }
      },
      componentVisitor
    );
  }
};
