import { hasDirective } from "#template-lint/src/support/vue/ast/ast.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isEmptyValueDirective } from "#template-lint/src/support/vue/template/template-attributes.js";

const NON_ARRAY_TYPES = new Set([
  "ObjectExpression",
  "ClassExpression",
  "ArrowFunctionExpression",
  "FunctionExpression",
  "Literal",
  "TemplateLiteral",
  "UnaryExpression",
  "BinaryExpression",
  "UpdateExpression"
]);

function verifyMemoExpression({ context, expression, expressions }) {
  if (NON_ARRAY_TYPES.has(expression.type)) {
    context.report({
      node: expression,
      messageId: "expectedArray"
    });
    return;
  }

  switch (expression.type) {
    case "AssignmentExpression": {
      expressions.push(expression.right);
      break;
    }

    case "TSAsExpression": {
      expressions.push(expression.expression);
      break;
    }

    case "SequenceExpression": {
      const lastExpression = expression.expressions.at(-1);
      if (lastExpression) {
        expressions.push(lastExpression);
      }

      break;
    }

    case "ConditionalExpression": {
      expressions.push(expression.consequent, expression.alternate);
      break;
    }

    default: {
      break;
    }
  }
}

/** eslint-plugin-vue's `vue/valid-v-memo` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-memo` directives"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedArgument: "'v-memo' directives require no argument.",
      unexpectedModifier: "'v-memo' directives require no modifier.",
      expectedValue: "'v-memo' directives require that attribute value.",
      expectedArray: "'v-memo' directives require the attribute value to be an array.",
      insideVFor: "'v-memo' directive does not work inside 'v-for'."
    }
  },
  create(context) {
    let vForElement = null;
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          const isOuterVFor =
            !vForElement &&
            hasDirective({
              node,
              name: "for"
            });
          if (isOuterVFor) {
            vForElement = node;
          }
        },
        "VElement:exit"(node) {
          if (vForElement === node) {
            vForElement = null;
          }
        },
        "VAttribute[directive=true][key.name.name='memo']"(node) {
          if (vForElement && vForElement !== node.parent.parent) {
            context.report({
              node: node.key,
              messageId: "insideVFor"
            });
          }

          if (node.key.argument) {
            context.report({
              node: node.key.argument,
              messageId: "unexpectedArgument"
            });
          }

          const lastModifier = node.key.modifiers.at(-1);
          if (lastModifier) {
            context.report({
              node,
              loc: {
                start: node.key.modifiers[0].loc.start,
                end: lastModifier.loc.end
              },
              messageId: "unexpectedModifier"
            });
          }

          if (
            !node.value ||
            isEmptyValueDirective({
              node,
              context
            })
          ) {
            context.report({
              node,
              messageId: "expectedValue"
            });
            return;
          }

          if (!node.value.expression) {
            return;
          }

          const expressions = [node.value.expression];
          for (let expression = expressions.pop(); expression; expression = expressions.pop()) {
            verifyMemoExpression({
              context,
              expression,
              expressions
            });
          }
        }
      }
    });
  }
};
