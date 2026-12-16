import { findProperty, findVariable, isInRange, isWithinTypeNode } from "#template-lint/src/support/vue/ast/ast.js";
import { hasWithDefaults } from "#template-lint/src/support/vue/component/component-definitions.js";
import {
  compositingVisitors,
  defineVueVisitor,
  getScriptSetupElement
} from "#template-lint/src/support/vue/component/visitors.js";
import { candidateOf } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const TOP_LEVEL_DECLARATOR = "Program > VariableDeclaration > VariableDeclarator";
const TOP_LEVEL_STATEMENT = "Program > ExpressionStatement";

/** Calls `onMacro` for each top-level call of the `<script setup>` compiler macro `macroName` */
function defineMacroVisitor({ scriptSetup, macroName, onMacro }) {
  let candidateMacro = null;
  function enterStatement(node) {
    candidateMacro ??= candidateOf(node);
  }

  function exitStatement(node) {
    const isCandidateStatement = candidateMacro === candidateOf(node);
    if (isCandidateStatement) {
      candidateMacro = null;
    }
  }

  function isMacroNode(node) {
    const isWrappedProps = macroName === "defineProps" && hasWithDefaults(node) && candidateMacro === node.parent;
    return candidateMacro === node || isWrappedProps;
  }

  return {
    [TOP_LEVEL_DECLARATOR]: enterStatement,
    [TOP_LEVEL_STATEMENT]: enterStatement,
    [`${TOP_LEVEL_DECLARATOR}:exit`]: exitStatement,
    [`${TOP_LEVEL_STATEMENT}:exit`]: exitStatement,
    CallExpression(node) {
      const isMacro =
        candidateMacro &&
        isInRange({
          rangeOrNode: scriptSetup.range,
          target: node
        }) &&
        node.callee.type === "Identifier" &&
        node.callee.name === macroName &&
        isMacroNode(node);
      if (isMacro) {
        onMacro(node);
      }
    }
  };
}

function isLocalReference({ context, node, definition, scriptSetup }) {
  const variable = findVariable({
    context,
    node
  });
  const isUnresolved =
    !variable || variable.references.every(reference => reference.identifier !== node) || variable.defs.length === 0;
  if (isUnresolved) {
    return false;
  }

  const isOutsideScope = variable.defs.some(
    def =>
      def.type === "ImportBinding" ||
      !isInRange({
        rangeOrNode: scriptSetup.range,
        target: def.name
      }) ||
      isInRange({
        rangeOrNode: definition.range,
        target: def.name
      })
  );
  return !isOutsideScope && !isWithinTypeNode(node);
}

/** The shared body of `valid-define-props` and `valid-define-emits` */
export function createDefineMacroRule({ macroName, optionName }) {
  return context => {
    const scriptSetup = getScriptSetupElement(context);
    if (!scriptSetup) {
      return {};
    }

    const definitionExpressions = new Set();
    const macroNodes = [];
    let hasDefaultExport = false;
    let emptyMacro = null;
    function onMacro(node) {
      macroNodes.push(node);
      const typeArguments = "typeArguments" in node ? node.typeArguments : node.typeParameters;
      const hasTypeArguments = Boolean(typeArguments && typeArguments.params.length > 0);
      if (node.arguments.length === 0) {
        if (!hasTypeArguments) {
          emptyMacro = node;
        }

        return;
      }

      if (hasTypeArguments) {
        context.report({
          node,
          messageId: "hasTypeAndArg"
        });
        return;
      }

      definitionExpressions.add(node.arguments[0]);
    }
    function reportAll(messageId) {
      for (const node of macroNodes) {
        context.report({
          node,
          messageId
        });
      }
    }
    const scriptSetupVisitor = defineMacroVisitor({
      scriptSetup,
      macroName,
      onMacro
    });
    function isInScriptSetup(node) {
      return isInRange({
        rangeOrNode: scriptSetup.range,
        target: node
      });
    }
    return compositingVisitors(
      scriptSetupVisitor,
      {
        Identifier(node) {
          if (!isInScriptSetup(node)) {
            return;
          }

          for (const definition of definitionExpressions) {
            const isReported =
              isInRange({
                rangeOrNode: definition.range,
                target: node
              }) &&
              isLocalReference({
                context,
                node,
                definition,
                scriptSetup
              });
            if (isReported) {
              context.report({
                node,
                messageId: "referencingLocally"
              });
            }
          }
        }
      },
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(node, { type }) {
            const isSeparateExport =
              type === "export" &&
              !isInRange({
                rangeOrNode: scriptSetup.range,
                target: node
              });
            if (!isSeparateExport) {
              return;
            }

            hasDefaultExport = Boolean(
              findProperty({
                node,
                name: optionName
              })
            );
          }
        }
      }),
      {
        "Program:exit"() {
          if (macroNodes.length === 0) {
            return;
          }

          if (macroNodes.length > 1) {
            reportAll("multiple");
            return;
          }

          if (emptyMacro) {
            if (!hasDefaultExport) {
              context.report({
                node: emptyMacro,
                messageId: "notDefined"
              });
            }

            return;
          }

          if (hasDefaultExport) {
            reportAll("definedInBoth");
          }
        }
      }
    );
  };
}
