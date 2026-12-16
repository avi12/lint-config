import { equalTokens } from "#template-lint/src/support/svelte/ast-utils.js";

const SYMMETRIC_LOGICAL_OPERATORS = new Set(["||", "&&"]);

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

function* iterateIfElseIf(node) {
  let target = node;
  while (
    target.parent.type === "SvelteElseBlock" &&
    target.parent.children.includes(target) &&
    target.parent.parent.type === "SvelteIfBlock"
  ) {
    yield target.parent.parent;
    target = target.parent.parent;
  }
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      unexpected:
        "This branch can never execute. Its condition is a duplicate or covered by previous conditions in the `{#if}` / `{:else if}` chain."
    }
  },
  create(context) {
    const { sourceCode } = context;

    function isEqual({ left, right }) {
      if (left.type !== right.type) {
        return false;
      }

      const isSameSymmetricOperator =
        left.type === "LogicalExpression" &&
        SYMMETRIC_LOGICAL_OPERATORS.has(left.operator) &&
        left.operator === right.operator;
      if (isSameSymmetricOperator) {
        return (
          (isEqual({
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
            }))
        );
      }

      return equalTokens({
        left,
        right,
        sourceCode
      });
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

    return {
      SvelteIfBlock(node) {
        const test = node.expression;
        const isAndChain = test.type === "LogicalExpression" && test.operator === "&&";
        const listToCheck = (isAndChain ? [...splitByAnd(test), test] : [test]).map(buildOrOperands);
        for (const previousBlock of iterateIfElseIf(node)) {
          if (!previousBlock.expression) {
            continue;
          }

          const previousOrOperands = buildOrOperands(previousBlock.expression);
          for (const condition of listToCheck) {
            condition.operands = condition.operands.filter(
              orOperand =>
                !previousOrOperands.operands.some(previousOperand =>
                  isSubset({
                    operandsA: previousOperand,
                    operandsB: orOperand
                  })
                )
            );

            if (!condition.operands.length) {
              context.report({
                node: condition.node,
                messageId: "unexpected"
              });
              return;
            }
          }
        }
      }
    };
  }
};
