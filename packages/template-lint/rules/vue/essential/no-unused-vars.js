import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const UNDERSCORE_PATTERN = "^_";

function groupingVariables(element) {
  const groups = new Map();
  for (const variable of element.variables) {
    const group = groups.get(variable.kind) ?? [];
    group.push(variable);
    groups.set(variable.kind, group);
  }

  return groups.values();
}

function isDestructuringVar(variable) {
  for (let parent = variable.id.parent; parent; parent = parent.parent) {
    if (parent.type === "VForExpression" || parent.type === "VSlotScopeExpression") {
      return false;
    }

    if (parent.type === "Property" || parent.type === "ArrayPattern") {
      return true;
    }
  }

  return false;
}

function isUsedAsComponentTag({ name, element }) {
  return element.children.some(
    child =>
      child.type === "VElement" &&
      (child.rawName === name ||
        isUsedAsComponentTag({
          name,
          element: child
        }))
  );
}

/** eslint-plugin-vue's `vue/no-unused-vars`: unused `v-for` and scope variables */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow unused variable definitions of v-for directives or scope attributes",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    hasSuggestions: true,
    schema: [
      {
        type: "object",
        properties: {
          ignorePattern: {
            type: "string"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unusedVariable: "'{{name}}' is defined but never used.",
      replaceWithUnderscore: "Replace `{{name}}` with `_{{name}}` to ignore the unused variable."
    }
  },
  create(context) {
    const ignorePattern = context.options[0]?.ignorePattern;
    const ignoreRegExp = ignorePattern ? new RegExp(ignorePattern, "u") : null;

    function checkVariableGroup({ variables, element }) {
      let hasAfterUsed = false;
      for (const variable of variables.toReversed()) {
        if (variable.references.length > 0) {
          hasAfterUsed = true;
          continue;
        }

        const { id } = variable;
        const isIgnored =
          ignoreRegExp?.test(id.name) ||
          (hasAfterUsed && !isDestructuringVar(variable)) ||
          isUsedAsComponentTag({
            name: id.name,
            element
          });
        if (isIgnored) {
          continue;
        }

        context.report({
          node: id,
          loc: id.loc,
          messageId: "unusedVariable",
          data: {
            name: id.name
          },
          suggest:
            ignorePattern === UNDERSCORE_PATTERN
              ? [
                  {
                    messageId: "replaceWithUnderscore",
                    data: {
                      name: id.name
                    },
                    fix: fixer => fixer.replaceText(id, `_${id.name}`)
                  }
                ]
              : []
        });
      }
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          for (const variables of groupingVariables(node)) {
            checkVariableGroup({
              variables,
              element: node
            });
          }
        }
      }
    });
  }
};
