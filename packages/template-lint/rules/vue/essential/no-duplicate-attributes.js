import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

function getName(attribute) {
  if (!attribute.directive) {
    return attribute.key.name;
  }

  const { argument } = attribute.key;
  const isBoundName = attribute.key.name.name === "bind" && argument?.type === "VIdentifier";
  return (isBoundName && argument.name) || null;
}

/** eslint-plugin-vue's `vue/no-duplicate-attributes` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow duplication of attributes"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          allowCoexistClass: {
            type: "boolean"
          },
          allowCoexistStyle: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      duplicateAttribute: "Duplicate attribute '{{name}}'."
    }
  },
  create(context) {
    const options = context.options[0] ?? {};
    const shouldAllowCoexistStyle = options.allowCoexistStyle !== false;
    const shouldAllowCoexistClass = options.allowCoexistClass !== false;
    const directiveNames = new Set();
    const attributeNames = new Set();

    function isDuplicate({ name, isDirective }) {
      const isCoexisting =
        (shouldAllowCoexistStyle && name === "style") || (shouldAllowCoexistClass && name === "class");
      if (isCoexisting) {
        return isDirective ? directiveNames.has(name) : attributeNames.has(name);
      }

      return directiveNames.has(name) || attributeNames.has(name);
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VStartTag() {
          directiveNames.clear();
          attributeNames.clear();
        },
        VAttribute(node) {
          const name = getName(node);
          if (name === null || name === undefined) {
            return;
          }

          if (
            isDuplicate({
              name,
              isDirective: node.directive
            })
          ) {
            context.report({
              node,
              loc: node.loc,
              messageId: "duplicateAttribute",
              data: {
                name
              }
            });
          }

          const names = node.directive ? directiveNames : attributeNames;
          names.add(name);
        }
      }
    });
  }
};
