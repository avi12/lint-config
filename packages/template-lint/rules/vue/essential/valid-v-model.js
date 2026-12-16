import { hasAttribute } from "#template-lint/src/support/vue/ast/ast.js";
import { directiveVisitor, isMissingValue } from "#template-lint/src/support/vue/template/directive-checks.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

const VALID_MODIFIERS = new Set(["lazy", "number", "trim"]);
const FORM_ELEMENTS = new Set(["input", "select", "textarea"]);
const NON_MODEL_COMPONENTS = new Set(["keep-alive", "slot", "transition", "transition-group"]);

function isValidElement(node) {
  const { name } = node;
  return (
    FORM_ELEMENTS.has(name) ||
    (!NON_MODEL_COMPONENTS.has(name) &&
      isCustomComponent({
        node
      }))
  );
}

function isOptionalChainingMemberExpression(node) {
  return node.type === "ChainExpression" && node.expression.type === "MemberExpression";
}

function isLhs(node) {
  switch (node.type) {
    case "TSAsExpression":
    case "TSNonNullExpression":
      return isLhs(node.expression);
    case "Identifier":
    case "MemberExpression":
      return true;
    default:
      return false;
  }
}

function isMaybeNullObjectMemberExpression(node) {
  if (node.type !== "MemberExpression") {
    return false;
  }

  switch (node.object.type) {
    case "ChainExpression":
      return true;
    case "Literal":
      return node.object.value === null && !node.object.bigint;
    case "MemberExpression":
      return isMaybeNullObjectMemberExpression(node.object);
    default:
      return false;
  }
}

function getVariable({ name, leafNode }) {
  for (let node = leafNode; node != null; node = node.parent) {
    const variable = node.variables?.find(candidate => candidate.id.name === name);
    if (variable != null) {
      return variable;
    }

    if (node.parent.type === "VDocumentFragment") {
      return null;
    }
  }

  return null;
}

function expressionMessageId(expression) {
  if (isOptionalChainingMemberExpression(expression)) {
    return "unexpectedOptionalChaining";
  }

  if (!isLhs(expression)) {
    return "unexpectedNonLhsExpression";
  }

  return isMaybeNullObjectMemberExpression(expression) ? "unexpectedNullObject" : null;
}

/** eslint-plugin-vue's `vue/valid-v-model` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-model` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-model.html"
    },
    fixable: null,
    schema: [],
    messages: {
      unexpectedInvalidElement: "'v-model' directives aren't supported on <{{name}}> elements.",
      unexpectedInputFile: "'v-model' directives don't support 'file' input type.",
      unexpectedArgument: "'v-model' directives require no argument.",
      unexpectedModifier: "'v-model' directives don't support the modifier '{{name}}'.",
      missingValue: "'v-model' directives require that attribute value.",
      unexpectedOptionalChaining: "Optional chaining cannot appear in 'v-model' directives.",
      unexpectedNonLhsExpression: "'v-model' directives require the attribute value which is valid as LHS.",
      unexpectedNullObject: "'v-model' directive has potential null object property access.",
      unexpectedUpdateIterationVariable:
        "'v-model' directives cannot update the iteration variable '{{varName}}' itself."
    }
  },
  create(context) {
    function checkElementSupport({ node, element }) {
      const { name } = element;
      if (!isValidElement(element)) {
        context.report({
          node,
          messageId: "unexpectedInvalidElement",
          data: {
            name
          }
        });
      }

      const isFileInput =
        name === "input" &&
        hasAttribute({
          node: element,
          name: "type",
          value: "file"
        });
      if (isFileInput) {
        context.report({
          node,
          messageId: "unexpectedInputFile"
        });
      }

      if (isCustomComponent({ node: element })) {
        return;
      }

      if (node.key.argument) {
        context.report({
          node: node.key.argument,
          messageId: "unexpectedArgument"
        });
      }

      for (const modifier of node.key.modifiers) {
        if (!VALID_MODIFIERS.has(modifier.name)) {
          context.report({
            node: modifier,
            messageId: "unexpectedModifier",
            data: {
              name: modifier.name
            }
          });
        }
      }
    }
    return directiveVisitor({
      context,
      name: "model",
      visit(node) {
        const element = node.parent.parent;
        checkElementSupport({
          node,
          element
        });

        if (
          isMissingValue({
            context,
            node
          })
        ) {
          context.report({
            node,
            messageId: "missingValue"
          });
          return;
        }

        const { expression } = node.value;
        if (!expression) {
          return;
        }

        const messageId = expressionMessageId(expression);
        if (messageId) {
          context.report({
            node: expression,
            messageId
          });
        }

        for (const { id } of node.value.references) {
          const isIterationVariable =
            id.parent.type === "VExpressionContainer" &&
            getVariable({
              name: id.name,
              leafNode: element
            }) != null;
          if (isIterationVariable) {
            context.report({
              node: expression,
              messageId: "unexpectedUpdateIterationVariable",
              data: {
                varName: id.name
              }
            });
          }
        }
      }
    });
  }
};
