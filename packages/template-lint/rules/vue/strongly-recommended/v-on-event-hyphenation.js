import { getConverter } from "#template-lint/src/support/vue/ast/casing.js";
import { toRegExpGroupMatcher } from "#template-lint/src/support/vue/ast/regexp.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";
import { isCustomComponent } from "#template-lint/src/support/vue/template/elements.js";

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

/** eslint-plugin-vue's `vue/v-on-event-hyphenation` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce v-on event naming style on custom components in template",
      categories: ["vue3-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/v-on-event-hyphenation.html",
      defaultOptions: {
        vue3: [
          "always",
          {
            autofix: true
          }
        ]
      }
    },
    fixable: "code",
    schema: [
      {
        enum: ["always", "never"]
      },
      {
        type: "object",
        properties: {
          autofix: {
            type: "boolean"
          },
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
      mustBeHyphenated: "v-on event '{{text}}' must be hyphenated.",
      cannotBeHyphenated: "v-on event '{{text}}' can't be hyphenated."
    }
  },
  create(context) {
    const { sourceCode } = context;
    const [option, optionsPayload] = context.options;
    const shouldUseHyphenated = option !== "never";
    const ignoredAttributes = optionsPayload?.ignore ?? [];
    const isIgnoredTag = toRegExpGroupMatcher(optionsPayload?.ignoreTags);
    const shouldAutofix = Boolean(optionsPayload?.autofix);
    const caseConverter = getConverter(shouldUseHyphenated ? "kebab-case" : "camelCase");
    function isIgnoredAttribute(value) {
      if (ignoredAttributes.some(attribute => value.includes(attribute))) {
        return true;
      }

      return shouldUseHyphenated ? value.toLowerCase() === value : !value.includes("-");
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='on']"(node) {
          const element = node.parent.parent;
          const { argument } = node.key;
          const isCandidate =
            isCustomComponent({
              node: element
            }) &&
            !isIgnoredTag(element.rawName) &&
            argument?.type === "VIdentifier";
          if (!isCandidate) {
            return;
          }

          const name = argument.rawName;
          if (!name || isIgnoredAttribute(name)) {
            return;
          }

          const isFixable = shouldAutofix && !name.includes("_");
          context.report({
            node: node.key,
            loc: node.loc,
            messageId: shouldUseHyphenated ? "mustBeHyphenated" : "cannotBeHyphenated",
            data: {
              text: sourceCode.getText(node.key)
            },
            fix: isFixable ? fixer => fixer.replaceText(argument, caseConverter(name)) : null
          });
        }
      }
    });
  }
};
