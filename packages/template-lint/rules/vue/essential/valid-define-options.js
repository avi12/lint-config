import { findProperty, findVariable, isInRange } from "#template-lint/src/support/vue/ast/ast.js";
import { isWithinTypeNode } from "#template-lint/src/support/vue/ast/ast.js";
import { compositingVisitors, getScriptSetupElement } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const DISALLOWED_OPTIONS = [
  ["props", "defineProps"],
  ["emits", "defineEmits"],
  ["expose", "defineExpose"],
  ["slots", "defineSlots"]
];

function isAllowedDefinition({ definition, scriptSetup, defineOptions }) {
  return (
    definition.type === "ImportBinding" ||
    !isInRange({
      rangeOrNode: scriptSetup.range,
      target: definition.name
    }) ||
    isInRange({
      rangeOrNode: defineOptions.range,
      target: definition.name
    }) ||
    (definition.type === "Variable" &&
      definition.parent.kind === "const" &&
      definition.node.init &&
      definition.node.init.type === "Literal")
  );
}

/** eslint-plugin-vue's `vue/valid-define-options` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `defineOptions` compiler macro"
    },
    fixable: null,
    schema: [],
    messages: {
      referencingLocally: "`defineOptions` is referencing locally declared variables.",
      multiple: "`defineOptions` has been called multiple times.",
      notDefined: "Options are not defined.",
      disallowProp: "`defineOptions()` cannot be used to declare `{{propName}}`. Use `{{insteadMacro}}()` instead.",
      typeArgs: "`defineOptions()` cannot accept type arguments."
    }
  },
  create(context) {
    const scriptSetup = getScriptSetupElement(context);
    if (!scriptSetup) {
      return {};
    }

    const optionsDefExpressions = new Set();
    const defineOptionsNodes = [];

    function verifyDefinition(node) {
      const [define] = node.arguments;
      if (define.type === "ObjectExpression") {
        for (const [propName, insteadMacro] of DISALLOWED_OPTIONS) {
          if (
            findProperty({
              node: define,
              name: propName
            })
          ) {
            context.report({
              node,
              messageId: "disallowProp",
              data: {
                propName,
                insteadMacro
              }
            });
          }
        }
      }

      optionsDefExpressions.add(define);
    }

    function isReferencingLocally({ node, defineOptions }) {
      const variable = findVariable({
        context,
        node
      });
      const isSkipped =
        !variable ||
        variable.references.every(reference => reference.identifier !== node) ||
        variable.defs.length === 0 ||
        variable.defs.some(definition =>
          isAllowedDefinition({
            definition,
            scriptSetup,
            defineOptions
          })
        ) ||
        isWithinTypeNode(node);
      return !isSkipped;
    }

    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefineOptionsEnter(node) {
            defineOptionsNodes.push(node);

            if (node.arguments.length > 0) {
              verifyDefinition(node);
            } else {
              context.report({
                node,
                messageId: "notDefined"
              });
            }

            const typeArguments = "typeArguments" in node ? node.typeArguments : node.typeParameters;
            if (typeArguments) {
              context.report({
                node: typeArguments,
                messageId: "typeArgs"
              });
            }
          },
          Identifier(node) {
            for (const defineOptions of optionsDefExpressions) {
              const isReported =
                isInRange({
                  rangeOrNode: defineOptions.range,
                  target: node
                }) &&
                isReferencingLocally({
                  node,
                  defineOptions
                });
              if (isReported) {
                context.report({
                  node,
                  messageId: "referencingLocally"
                });
              }
            }
          }
        }
      }),
      {
        "Program:exit"() {
          if (defineOptionsNodes.length <= 1) {
            return;
          }

          for (const node of defineOptionsNodes) {
            context.report({
              node,
              messageId: "multiple"
            });
          }
        }
      }
    );
  }
};
