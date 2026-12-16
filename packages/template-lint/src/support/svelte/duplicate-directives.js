import { equalTokens } from "./ast-utils.js";

function isSameExpression({ left, right, sourceCode }) {
  if (!left || !right) {
    return left === right;
  }

  return equalTokens({
    left,
    right,
    sourceCode
  });
}

/**
 * The visitors behind `no-dupe-on-directives` and `no-dupe-use-directives`: groups a start tag's directives of `kind`
 * by `keyOf` and identical expression, then reports each member of a group of two or more, with `dataOf(key)` plus the
 * line of the group's other first member.
 */
export function createDuplicateDirectiveVisitors({ context, kind, keyOf, dataOf }) {
  const { sourceCode } = context;
  const groupsByKey = new Map();
  return {
    SvelteDirective(node) {
      if (node.kind !== kind) {
        return;
      }

      const key = keyOf(node);
      const groups = groupsByKey.get(key);
      if (!groups) {
        groupsByKey.set(key, [
          {
            expression: node.expression,
            nodes: [node]
          }
        ]);
        return;
      }

      const group = groups.find(candidate =>
        isSameExpression({
          left: candidate.expression,
          right: node.expression,
          sourceCode
        })
      );
      if (!group) {
        groups.push({
          expression: node.expression,
          nodes: [node]
        });
        return;
      }

      group.nodes.push(node);
    },
    "SvelteStartTag:exit"() {
      for (const [key, groups] of groupsByKey) {
        for (const { nodes } of groups) {
          if (nodes.length < 2) {
            continue;
          }

          for (const node of nodes) {
            const other = nodes[0] === node ? nodes[1] : nodes[0];
            context.report({
              node,
              messageId: "duplication",
              data: {
                ...dataOf(key),
                lineNo: String(other.loc.start.line)
              }
            });
          }
        }
      }

      groupsByKey.clear();
    }
  };
}
