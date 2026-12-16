import { getDirective } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { equalTokens } from "#template-lint/src/support/vue/template/template-attributes.js";
import { prevSibling } from "#template-lint/src/support/vue/template/template-nodes.js";

function splitByLogicalOperator({ operator, node }) {
  if (node.type === "LogicalExpression" && node.operator === operator) {
    return [
      ...splitByLogicalOperator({
        operator,
        node: node.left
      }),
      ...splitByLogicalOperator({
        operator,
        node: node.right
      })
    ];
  }

  return [node];
}

function splitByOr(node) {
  return splitByLogicalOperator({
    operator: "||",
    node
  });
}

function splitByAnd(node) {
  return splitByLogicalOperator({
    operator: "&&",
    node
  });
}

function buildOrOperands(node) {
  return {
    node,
    operands: splitByOr(node).map(orOperand => ({
      node: orOperand,
      operands: splitByAnd(orOperand)
    }))
  };
}

/** eslint-plugin-vue's `vue/no-dupe-v-else-if` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow duplicate conditions in `v-if` / `v-else-if` chains"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected:
        "This branch can never execute. Its condition is a duplicate or covered by previous conditions in the `v-if` / `v-else-if` chain."
    }
  },
  create(context) {
    const tokenStore = context.sourceCode.parserServices.getTemplateBodyTokenStore?.();

    function isEqual({ left, right }) {
      if (left.type !== right.type) {
        return false;
      }

      if (
        equalTokens({
          left,
          right,
          tokenStore
        })
      ) {
        return true;
      }

      const isSameLogical =
        left.type === "LogicalExpression" &&
        right.type === "LogicalExpression" &&
        (left.operator === "||" || left.operator === "&&") &&
        left.operator === right.operator;
      return (
        isSameLogical &&
        ((isEqual({
          left: left.left,
          right: right.left
        }) &&
          isEqual({
            left: left.right,
            right: right.right
          })) ||
          (isEqual({
            left: left.left,
            right: right.right
          }) &&
            isEqual({
              left: left.right,
              right: right.left
            })))
      );
    }

    function isSubset({ operandsA, operandsB }) {
      return operandsA.operands.every(operandA =>
        operandsB.operands.some(operandB =>
          isEqual({
            left: operandA,
            right: operandB
          })
        )
      );
    }

    function verifyAgainst({ listToCheck, currentTestDirective }) {
      const currentOrOperands = buildOrOperands(currentTestDirective.value.expression);
      for (const condition of listToCheck) {
        condition.operands = condition.operands.filter(orOperand =>
          currentOrOperands.operands.every(
            currentOrOperand =>
              !isSubset({
                operandsA: currentOrOperand,
                operandsB: orOperand
              })
          )
        );

        if (condition.operands.length === 0) {
          context.report({
            node: condition.node,
            messageId: "unexpected"
          });
          return true;
        }
      }

      return false;
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='else-if']"(node) {
          const test = node.value?.expression;
          if (!test) {
            return;
          }

          const isAndChain = test.type === "LogicalExpression" && test.operator === "&&";
          const listToCheck = (isAndChain ? [...splitByAnd(test), test] : [test]).map(buildOrOperands);
          for (let current = prevSibling(node.parent.parent); current; current = prevSibling(current)) {
            const vIf = getDirective({
              node: current,
              name: "if"
            });
            const currentTestDirective =
              vIf ||
              getDirective({
                node: current,
                name: "else-if"
              });
            if (!currentTestDirective) {
              return;
            }

            const hasReported =
              currentTestDirective.value?.expression &&
              verifyAgainst({
                listToCheck,
                currentTestDirective
              });
            if (hasReported || vIf) {
              return;
            }
          }
        }
      }
    });
  }
};
