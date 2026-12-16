import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

function getVForUsingIterationVar(vIf) {
  if (!vIf.value) {
    return null;
  }

  const element = vIf.parent.parent;
  for (const reference of vIf.value.references) {
    const targetVFor = element.variables.find(
      variable => variable.id.name === reference.id.name && variable.kind === "v-for"
    );
    if (targetVFor) {
      return targetVFor;
    }
  }

  return null;
}

/** eslint-plugin-vue's `vue/no-use-v-if-with-v-for`: `v-if` beside `v-for` on one element */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow using `v-if` on the same element as `v-for`",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          allowUsingIterationVar: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      movedToWrapper: "This 'v-if' should be moved to the wrapper element.",
      shouldUseComputed:
        "The '{{iteratorName}}' {{kind}} inside 'v-for' directive should be replaced with a computed property that returns filtered array instead. You should not mix 'v-for' with 'v-if'."
    }
  },
  create(context) {
    const shouldAllowUsingIterationVar = context.options[0]?.allowUsingIterationVar === true;
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='if']"(node) {
          const element = node.parent.parent;
          if (
            !hasDirective({
              node: element,
              name: "for"
            })
          ) {
            return;
          }

          const vForVariable = getVForUsingIterationVar(node);
          if (!vForVariable) {
            context.report({
              node,
              loc: node.loc,
              messageId: "movedToWrapper"
            });
            return;
          }

          if (shouldAllowUsingIterationVar) {
            return;
          }

          let vForExpression = vForVariable.id.parent;
          while (vForExpression.type !== "VForExpression") {
            vForExpression = vForExpression.parent;
          }

          const iteratorNode = vForExpression.right;
          const isIdentifier = iteratorNode.type === "Identifier";
          context.report({
            node,
            loc: node.loc,
            messageId: "shouldUseComputed",
            data: {
              iteratorName: isIdentifier ? iteratorNode.name : context.sourceCode.getText(iteratorNode),
              kind: isIdentifier ? "variable" : "expression"
            }
          });
        }
      }
    });
  }
};
