import { getExactConverter } from "#template-lint/src/support/vue/ast/casing.js";
import { toRegExpGroupMatcher } from "#template-lint/src/support/vue/ast/regexp.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { SVG_ATTRIBUTES_WEIRD_CASE } from "#template-lint/src/support/vue/data/svg-attribute-names.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

const ALWAYS_IGNORED = ["data-", "aria-", "slot-scope", ...SVG_ATTRIBUTES_WEIRD_CASE];
const IGNORE_ITEMS = {
  allOf: [
    {
      type: "string"
    },
    {
      not: {
        type: "string",
        pattern: ":exit$"
      }
    },
    {
      not: {
        type: "string",
        pattern: String.raw`^\s*$`
      }
    }
  ]
};

function getAttributeName(node) {
  if (!node.directive) {
    return node.key.rawName;
  }

  const isNamedBinding =
    (node.key.name.name === "bind" || node.key.name.name === "model") && node.key.argument?.type === "VIdentifier";
  return isNamedBinding ? node.key.argument.rawName : null;
}

/** eslint-plugin-vue's `vue/attribute-hyphenation` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce attribute naming style on custom components in template",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/attribute-hyphenation.html"
    },
    fixable: "code",
    schema: [
      {
        enum: ["always", "never"]
      },
      {
        type: "object",
        properties: {
          ignore: {
            type: "array",
            items: IGNORE_ITEMS,
            uniqueItems: true
          },
          ignoreTags: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      mustBeHyphenated: "Attribute '{{text}}' must be hyphenated.",
      cannotBeHyphenated: "Attribute '{{text}}' can't be hyphenated."
    }
  },
  create(context) {
    const { sourceCode } = context;
    const [option, optionsPayload] = context.options;
    const shouldUseHyphenated = option !== "never";
    const isIgnoredTagName = toRegExpGroupMatcher(optionsPayload?.ignoreTags);
    const ignoredAttributes = [...ALWAYS_IGNORED, ...(optionsPayload?.ignore ?? [])];
    const caseConverter = getExactConverter(shouldUseHyphenated ? "kebab-case" : "camelCase");
    function isIgnoredAttribute(value) {
      if (ignoredAttributes.some(attribute => value.includes(attribute))) {
        return true;
      }

      return shouldUseHyphenated ? value.toLowerCase() === value : !value.includes("-");
    }

    function reportIssue({ node, name }) {
      const text = sourceCode.getText(node.key);
      context.report({
        node: node.key,
        loc: node.loc,
        messageId: shouldUseHyphenated ? "mustBeHyphenated" : "cannotBeHyphenated",
        data: {
          text
        },
        fix(fixer) {
          const isUnfixable = text.includes("_") || text.endsWith(".sync") || /^[A-Z]/u.test(name);
          return isUnfixable
            ? null
            : fixer.replaceText(
                node.key,
                text.replace(name, () => caseConverter(name))
              );
        }
      });
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VAttribute(node) {
          const element = node.parent.parent;
          const isCandidate =
            isCustomComponent({
              node: element
            }) || element.name === "slot";
          const isSkipped = !isCandidate || isIgnoredTagName(element.rawName);
          if (isSkipped) {
            return;
          }

          const name = getAttributeName(node);
          if (name === null || isIgnoredAttribute(name)) {
            return;
          }

          reportIssue({
            node,
            name
          });
        }
      }
    });
  }
};
