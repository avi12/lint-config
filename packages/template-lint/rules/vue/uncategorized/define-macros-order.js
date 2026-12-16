import { isDef, isInRange } from "#template-lint/src/support/vue/ast/ast.js";
import { compositingVisitors, getScriptSetupElement } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const MACROS_EMITS = "defineEmits";
const MACROS_PROPS = "defineProps";
const MACROS_OPTIONS = "defineOptions";
const MACROS_SLOTS = "defineSlots";
const MACROS_MODEL = "defineModel";
const MACROS_EXPOSE = "defineExpose";
const KNOWN_MACROS = new Set([MACROS_EMITS, MACROS_PROPS, MACROS_OPTIONS, MACROS_SLOTS, MACROS_MODEL, MACROS_EXPOSE]);
const DEFAULT_ORDER = [MACROS_PROPS, MACROS_EMITS];
const SKIP_STATEMENTS = new Set([
  "ImportDeclaration",
  "TSEnumDeclaration",
  "TSModuleDeclaration",
  "TSInterfaceDeclaration",
  "TSTypeAliasDeclaration",
  "DebuggerStatement",
  "EmptyStatement",
  "ExportNamedDeclaration"
]);
const CUSTOM_MACRO_CALL =
  "Program > ExpressionStatement > CallExpression, Program > VariableDeclaration > VariableDeclarator > CallExpression";

function isDeclareStatement(node) {
  return "declare" in node && node.declare === true;
}

function isUseStrictStatement(node) {
  return (
    node.type === "ExpressionStatement" && node.expression.type === "Literal" && node.expression.value === "use strict"
  );
}

function getTargetStatementPosition({ scriptSetup, program }) {
  for (const [index, item] of program.body.entries()) {
    const isTarget =
      isInRange({
        rangeOrNode: scriptSetup,
        target: item
      }) &&
      !SKIP_STATEMENTS.has(item.type) &&
      !isDeclareStatement(item) &&
      !isUseStrictStatement(item);
    if (isTarget) {
      return index;
    }
  }

  return -1;
}

function getDefineMacrosStatement(node) {
  if (!node.parent) {
    throw new Error("Node has no parent");
  }

  return node.parent.type === "Program" ? node : getDefineMacrosStatement(node.parent);
}

function createMover(sourceCode) {
  function getLineStartIndex({ token, previousToken }) {
    if (token.loc.start.line === previousToken.loc.end.line) {
      return previousToken.range[1];
    }

    return sourceCode.getIndexFromLoc({
      line: token.loc.start.line,
      column: 0
    });
  }

  function cutRange(node) {
    const beforeNodeToken = sourceCode.getTokenBefore(node);
    const nodeComment = sourceCode.getTokenAfter(beforeNodeToken, { includeComments: true });
    const nextNodeComment = sourceCode.getTokenAfter(node, { includeComments: true });
    return {
      beforeNodeToken,
      nodeComment,
      range: [
        getLineStartIndex({
          token: nodeComment,
          previousToken: beforeNodeToken
        }),
        getLineStartIndex({
          token: nextNodeComment,
          previousToken: node
        })
      ]
    };
  }

  function getInsertText({ textNode, target }) {
    const afterTargetComment = sourceCode.getTokenAfter(target, { includeComments: true });
    const afterText = sourceCode.text.slice(target.range[1], afterTargetComment.range[0]);
    const isInvalidResult = !textNode.endsWith(";") && !afterText.includes("\n");
    return textNode + afterText + (isInvalidResult ? ";" : "");
  }

  return {
    moveNodeBefore({ fixer, node, target }) {
      const { nodeComment, range } = cutRange(node);
      const beforeTargetToken = sourceCode.getTokenBefore(target);
      const targetComment = sourceCode.getTokenAfter(beforeTargetToken, { includeComments: true });
      const insertText = getInsertText({
        textNode: sourceCode.getText(node, node.range[0] - nodeComment.range[0]),
        target
      });
      return [fixer.insertTextBefore(targetComment, insertText), fixer.removeRange(range)];
    },
    moveNodeToLast({ fixer, node, target }) {
      const { beforeNodeToken, range } = cutRange(node);
      const textNode = sourceCode.getText(node, node.range[0] - beforeNodeToken.range[1]);
      return [fixer.insertTextAfter(target, textNode), fixer.removeRange(range)];
    }
  };
}

/** eslint-plugin-vue's `vue/define-macros-order`: the order of compiler macros at the top of `<script setup>` */
export default {
  meta: {
    type: "layout",
    docs: {
      description: "enforce order of compiler macros (`defineProps`, `defineEmits`, etc.)"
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
              type: "string",
              minLength: 1
            },
            uniqueItems: true
          },
          defineExposeLast: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      macrosNotAtTop:
        "{{macro}} should be placed at the top of `<script setup>` (after any potential import statements or type definitions).",
      macrosUnordered: "{{macro}} should be above {{before}}.",
      defineExposeNotTheLast: "`defineExpose` should be the last statement in `<script setup>`.",
      putExposeAtTheLast: "Put `defineExpose` as the last statement in `<script setup>`."
    }
  },
  create(context) {
    const scriptSetup = getScriptSetupElement(context);
    if (!scriptSetup) {
      return {};
    }

    const order = context.options[0]?.order || DEFAULT_ORDER;
    const shouldDefineExposeBeLast = context.options[0]?.defineExposeLast || false;
    const isExposeOrderConflict = shouldDefineExposeBeLast && order.includes(MACROS_EXPOSE);
    if (isExposeOrderConflict) {
      throw new Error("`defineExpose` macro can't be in the `order` array if `defineExposeLast` is true.");
    }

    const mover = createMover(context.sourceCode);
    const macrosNodes = new Map();
    let defineExposeNode;
    function setMacro(name) {
      return node => macrosNodes.set(name, [getDefineMacrosStatement(node)]);
    }

    function reportNotOnTop({ macro, nodes, before }) {
      const beforeMacro = order.find(macroName => (macrosNodes.get(macroName) ?? []).includes(before));
      context.report({
        node: nodes[0],
        loc: nodes[0].loc,
        messageId: beforeMacro ? "macrosUnordered" : "macrosNotAtTop",
        data: {
          macro,
          ...(beforeMacro ? { before: beforeMacro } : {})
        },
        *fix(fixer) {
          for (const node of nodes) {
            yield* mover.moveNodeBefore({
              fixer,
              node,
              target: before
            });
          }
        }
      });
    }

    function reportExposeNotOnBottom({ node, lastNode }) {
      context.report({
        node,
        loc: node.loc,
        messageId: "defineExposeNotTheLast",
        suggest: [
          {
            messageId: "putExposeAtTheLast",
            fix: fixer =>
              mover.moveNodeToLast({
                fixer,
                node,
                target: lastNode
              })
          }
        ]
      });
    }

    return compositingVisitors(
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsExit: setMacro(MACROS_PROPS),
          onDefineEmitsExit: setMacro(MACROS_EMITS),
          onDefineOptionsExit: setMacro(MACROS_OPTIONS),
          onDefineSlotsExit: setMacro(MACROS_SLOTS),
          onDefineModelExit(node) {
            const currentModelMacros = macrosNodes.get(MACROS_MODEL) ?? [];
            currentModelMacros.push(getDefineMacrosStatement(node));
            macrosNodes.set(MACROS_MODEL, currentModelMacros);
          },
          onDefineExposeExit(node) {
            defineExposeNode = getDefineMacrosStatement(node);
          },
          [CUSTOM_MACRO_CALL](node) {
            const isCustomMacro =
              node.callee?.type === "Identifier" &&
              order.includes(node.callee.name) &&
              !KNOWN_MACROS.has(node.callee.name);
            if (isCustomMacro) {
              macrosNodes.set(node.callee.name, [getDefineMacrosStatement(node)]);
            }
          }
        }
      }),
      {
        "Program:exit"(program) {
          const firstStatementIndex = getTargetStatementPosition({
            scriptSetup,
            program
          });
          const orderedList = order
            .flatMap(name =>
              (macrosNodes.get(name) ?? []).map(node => ({
                name,
                node
              }))
            )
            .filter(data => isDef(data.node));
          const lastNode = program.body.at(-1);
          if (shouldDefineExposeBeLast && defineExposeNode && lastNode && lastNode !== defineExposeNode) {
            reportExposeNotOnBottom({
              node: defineExposeNode,
              lastNode
            });
          }

          for (const [index, should] of orderedList.entries()) {
            const targetStatement = program.body[firstStatementIndex + index];
            if (should.node === targetStatement) {
              continue;
            }

            let moveTargetNodes = orderedList.slice(index).map(({ node }) => node);
            const targetStatementIndex = moveTargetNodes.indexOf(targetStatement);
            if (targetStatementIndex !== -1) {
              moveTargetNodes = moveTargetNodes.slice(0, targetStatementIndex);
            }

            reportNotOnTop({
              macro: should.name,
              nodes: moveTargetNodes,
              before: targetStatement
            });
            return;
          }
        }
      }
    );
  }
};
