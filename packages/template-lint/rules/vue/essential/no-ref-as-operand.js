import { findVariable } from "@eslint-community/eslint-utils";

import {
  getScope,
  getStaticPropertyName,
  getStringLiteralValue,
  isStringLiteral,
  skipChainExpression
} from "#template-lint/src/support/vue/ast/ast.js";
import { skipDefaultParamValue } from "#template-lint/src/support/vue/component/component-definitions.js";
import { findAssignmentProperty } from "#template-lint/src/support/vue/component/component-options.js";
import { extractRefObjectReferences } from "#template-lint/src/support/vue/component/composition-api-references.js";
import { compositingVisitors, defineVueVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const IGNORED_MEMBER_NAMES = new Set(["value", "effect"]);

function isRefInit(data) {
  const init = data?.variableDeclarator?.init;
  return init ? data.defineChain.includes(init) : false;
}

function hasNameParam(node) {
  const [nameNode] = node.arguments;
  return (
    Boolean(nameNode) &&
    isStringLiteral(nameNode) &&
    getStringLiteralValue({
      node: nameNode
    }) !== null
  );
}

function getCalleeMember(node) {
  const callee = skipChainExpression(node.callee);
  if (callee.type !== "MemberExpression") {
    return null;
  }

  const name = getStaticPropertyName(callee);
  return name
    ? {
        name,
        member: callee
      }
    : null;
}

/** eslint-plugin-vue's `vue/no-ref-as-operand`: a ref used as an operand without `.value` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow use of value wrapped by `ref()` (Composition API) as an operand",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: "code",
    schema: [],
    messages: {
      requireDotValue: "Must use `.value` to read or write the value wrapped by `{{method}}()`.",
      requireDotValueOfRef: "Must use `.value` to read or write the value of a ref."
    }
  },
  create(context) {
    let refReferences;
    const setupContexts = new Map();
    const programNode = context.sourceCode.ast;

    function collectReferenceIds({ node, referenceIds }) {
      const variable = findVariable(
        getScope({
          context,
          currentNode: node
        }),
        node
      );
      for (const reference of variable?.references ?? []) {
        referenceIds.add(reference.identifier);
      }
    }

    function reportIfRefWrapped(node) {
      const data = refReferences.get(node);
      if (!isRefInit(data)) {
        return;
      }

      context.report({
        node,
        messageId: "requireDotValue",
        data: {
          method: data.method
        },
        fix: fixer => fixer.insertTextAfter(node, ".value")
      });
    }

    function reportWrappedIdentifiers(node) {
      for (const argument of node.arguments) {
        if (argument.type === "Identifier") {
          reportIfRefWrapped(argument);
        }
      }
    }

    const callVisitor = {
      CallExpression(node, info) {
        if (!hasNameParam(node)) {
          return;
        }

        const setupContext = setupContexts.get(info ? info.node : programNode);
        if (!setupContext) {
          return;
        }

        const { contextReferenceIds, emitReferenceIds } = setupContext;
        if (node.callee.type === "Identifier" && emitReferenceIds.has(node.callee)) {
          reportWrappedIdentifiers(node);
          return;
        }

        const emit = getCalleeMember(node);
        const isContextEmit =
          emit?.name === "emit" &&
          emit.member.object.type === "Identifier" &&
          contextReferenceIds.has(emit.member.object);
        if (isContextEmit) {
          reportWrappedIdentifiers(node);
        }
      }
    };

    return compositingVisitors(
      {
        Program() {
          refReferences = extractRefObjectReferences(context);
        },
        "IfStatement>Identifier": reportIfRefWrapped,
        "SwitchStatement>Identifier": reportIfRefWrapped,
        "UnaryExpression>Identifier": reportIfRefWrapped,
        "UpdateExpression>Identifier": reportIfRefWrapped,
        "BinaryExpression>Identifier": reportIfRefWrapped,
        "AssignmentExpression>Identifier"(node) {
          const isPlainAssignment = node.parent.operator === "=";
          const isOperand = !isPlainAssignment || node.parent.left === node;
          if (isOperand) {
            reportIfRefWrapped(node);
          }
        },
        "LogicalExpression>Identifier"(node) {
          if (node.parent.left !== node) {
            return;
          }

          const data = refReferences.get(node);
          if (data?.variableDeclaration?.kind === "const") {
            reportIfRefWrapped(node);
          }
        },
        "ConditionalExpression>Identifier"(node) {
          if (node.parent.test === node) {
            reportIfRefWrapped(node);
          }
        },
        ":not(TaggedTemplateExpression)>TemplateLiteral>Identifier": reportIfRefWrapped,
        "MemberExpression>Identifier"(node) {
          if (node.parent.object !== node) {
            return;
          }

          const name = getStaticPropertyName(node.parent);
          if (name !== null && !IGNORED_MEMBER_NAMES.has(name)) {
            reportIfRefWrapped(node);
          }
        }
      },
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefineEmitsEnter(node) {
            const isDeclared = node.parent?.type === "VariableDeclarator" && node.parent.init === node;
            if (!isDeclared || node.parent.id.type !== "Identifier") {
              return;
            }

            const emitReferenceIds = new Set();
            collectReferenceIds({
              node: node.parent.id,
              referenceIds: emitReferenceIds
            });
            setupContexts.set(programNode, {
              contextReferenceIds: new Set(),
              emitReferenceIds
            });
          },
          ...callVisitor
        }
      }),
      defineVueVisitor({
        context,
        visitor: {
          onSetupFunctionEnter(node, { node: vueNode }) {
            const contextParam = skipDefaultParamValue(node.params[1]);
            if (!contextParam || contextParam.type === "RestElement" || contextParam.type === "ArrayPattern") {
              return;
            }

            const contextReferenceIds = new Set();
            const emitReferenceIds = new Set();
            if (contextParam.type === "ObjectPattern") {
              const emitProperty = findAssignmentProperty({
                pattern: contextParam,
                name: "emit"
              });
              if (emitProperty?.value.type !== "Identifier") {
                return;
              }

              collectReferenceIds({
                node: emitProperty.value,
                referenceIds: emitReferenceIds
              });
            } else {
              collectReferenceIds({
                node: contextParam,
                referenceIds: contextReferenceIds
              });
            }

            setupContexts.set(vueNode, {
              contextReferenceIds,
              emitReferenceIds
            });
          },
          ...callVisitor,
          onVueObjectExit(node) {
            setupContexts.delete(node);
          }
        }
      })
    );
  }
};
