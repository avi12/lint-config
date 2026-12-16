import { getDirective } from "#template-lint/src/support/vue/ast/ast.js";
import {
  directiveVisitor,
  isMissingValue,
  reportArgument,
  reportModifiers
} from "#template-lint/src/support/vue/template/directive-checks.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

function isIterationVariableOf({ vFor, name }) {
  return vFor.parent.parent.variables.some(variable => variable.id.name === name && variable.kind === "v-for");
}

function isUsingIterationVar({ vFor, vBindKey }) {
  if (vBindKey.value == null) {
    return false;
  }

  return vBindKey.value.references.some(reference =>
    isIterationVariableOf({
      vFor,
      name: reference.id.name
    })
  );
}

function checkKey({ context, vFor, element }) {
  const vBindKey = getDirective({
    node: element,
    name: "bind",
    argument: "key"
  });
  const hasKey = vBindKey != null;
  const isKeylessTemplate = !hasKey && element.name === "template";
  if (isKeylessTemplate) {
    for (const child of element.children) {
      if (child.type === "VElement") {
        checkChildKey({
          context,
          vFor,
          child
        });
      }
    }

    return;
  }

  const isKeylessComponent =
    !hasKey &&
    isCustomComponent({
      node: element
    });
  if (isKeylessComponent) {
    context.report({
      node: element.startTag,
      messageId: "requireKey"
    });
  }

  const isUnrelatedKey =
    hasKey &&
    !isUsingIterationVar({
      vFor,
      vBindKey
    });
  if (isUnrelatedKey) {
    context.report({
      node: vBindKey,
      messageId: "keyUseFVorVars"
    });
  }
}

function checkChildKey({ context, vFor, child }) {
  const childFor = getDirective({
    node: child,
    name: "for"
  });
  if (childFor != null) {
    const childForReferences = childFor.value?.references || [];
    const isNested = childForReferences.some(reference =>
      isIterationVariableOf({
        vFor,
        name: reference.id.name
      })
    );
    if (isNested) {
      return;
    }
  }

  checkKey({
    context,
    vFor,
    element: child
  });
}

/** eslint-plugin-vue's `vue/valid-v-for` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "enforce valid `v-for` directives",
      categories: ["vue3-essential", "vue2-essential"],
      url: "https://eslint.vuejs.org/rules/valid-v-for.html"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          allowEmptyAlias: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      requireKey: "Custom elements in iteration require 'v-bind:key' directives.",
      keyUseFVorVars:
        "Expected 'v-bind:key' directive to use the variables which are defined by the 'v-for' directive.",
      unexpectedArgument: "'v-for' directives require no argument.",
      unexpectedModifier: "'v-for' directives require no modifier.",
      expectedValue: "'v-for' directives require that attribute value.",
      unexpectedExpression: "'v-for' directives require the special syntax '<alias> in <expression>'.",
      invalidEmptyAlias: "Invalid empty alias.",
      invalidAlias: "Invalid alias '{{text}}'."
    }
  },
  create(context) {
    const { sourceCode } = context;
    const shouldAllowEmptyAlias = (context.options[0] || {}).allowEmptyAlias === true;
    function isValidAlias(alias) {
      return alias ? alias.type === "Identifier" : shouldAllowEmptyAlias;
    }
    function reportAlias({ alias, expression }) {
      if (alias === undefined || isValidAlias(alias)) {
        return;
      }

      if (!alias) {
        context.report({
          node: expression,
          messageId: "invalidEmptyAlias",
          data: {}
        });
        return;
      }

      context.report({
        node: alias,
        messageId: "invalidAlias",
        data: {
          text: sourceCode.getText(alias)
        }
      });
    }
    return directiveVisitor({
      context,
      name: "for",
      visit(node) {
        checkKey({
          context,
          vFor: node,
          element: node.parent.parent
        });
        reportArgument({
          context,
          node
        });
        reportModifiers({
          context,
          node
        });

        if (
          isMissingValue({
            context,
            node
          })
        ) {
          context.report({
            node,
            messageId: "expectedValue"
          });
          return;
        }

        const { expression } = node.value;
        if (expression == null) {
          return;
        }

        if (expression.type !== "VForExpression") {
          context.report({
            node: node.value,
            messageId: "unexpectedExpression"
          });
          return;
        }

        const [value, key, index] = expression.left;
        if (value === null && !shouldAllowEmptyAlias) {
          context.report({
            node: expression,
            messageId: "invalidEmptyAlias"
          });
        }

        reportAlias({
          alias: key,
          expression
        });
        reportAlias({
          alias: index,
          expression
        });
      }
    });
  }
};
