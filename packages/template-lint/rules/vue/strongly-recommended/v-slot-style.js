import { pascalCase } from "#template-lint/src/support/vue/ast/casing.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

const OPTION_KEYS = ["atComponent", "default", "named"];
const STYLE_ENUM = ["shorthand", "longform", "v-slot"];

function normalizeOptions(options) {
  const normalized = {
    atComponent: "v-slot",
    default: "shorthand",
    named: "shorthand"
  };
  if (typeof options === "string") {
    return {
      atComponent: options,
      default: options,
      named: options
    };
  }

  for (const key of OPTION_KEYS) {
    if (options?.[key] !== null && options?.[key] !== undefined) {
      normalized[key] = options[key];
    }
  }

  return normalized;
}

function getExpectedStyle({ options, node }) {
  const { argument } = node.key;
  const isDefaultSlot = !argument || (argument.type === "VIdentifier" && argument.name === "default");
  if (!isDefaultSlot) {
    return options.named;
  }

  return node.parent.parent.name === "template" ? options.default : options.atComponent;
}

function getActualStyle(node) {
  const { name, argument } = node.key;
  if (name.rawName === "#") {
    return "shorthand";
  }

  return argument ? "longform" : "v-slot";
}

function replacementOf({ expected, argumentText }) {
  switch (expected) {
    case "shorthand": {
      return `#${argumentText}`;
    }
    case "longform": {
      return `v-slot:${argumentText}`;
    }
    case "v-slot": {
      return "v-slot";
    }
    default: {
      return null;
    }
  }
}

/** eslint-plugin-vue's `vue/v-slot-style` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce `v-slot` directive style",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/v-slot-style.html"
    },
    fixable: "code",
    schema: [
      {
        oneOf: [
          {
            enum: ["shorthand", "longform"]
          },
          {
            type: "object",
            properties: {
              atComponent: {
                enum: STYLE_ENUM
              },
              default: {
                enum: STYLE_ENUM
              },
              named: {
                enum: ["shorthand", "longform"]
              }
            },
            additionalProperties: false
          }
        ]
      }
    ],
    messages: {
      expectedShorthand: "Expected '#{{argument}}' instead of '{{actual}}'.",
      expectedLongform: "Expected 'v-slot:{{argument}}' instead of '{{actual}}'.",
      expectedVSlot: "Expected 'v-slot' instead of '{{actual}}'."
    }
  },
  create(context) {
    const { sourceCode } = context;
    const options = normalizeOptions(context.options[0]);
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='slot']"(node) {
          const expected = getExpectedStyle({
            options,
            node
          });
          if (getActualStyle(node) === expected) {
            return;
          }

          const { name, argument } = node.key;
          const range = [name.range[0], (argument ?? name).range[1]];
          const argumentText = argument ? sourceCode.getText(argument) : "default";
          context.report({
            node,
            messageId: `expected${pascalCase(expected)}`,
            data: {
              actual: sourceCode.text.slice(range[0], range[1]),
              argument: argumentText
            },
            fix(fixer) {
              const replacement = replacementOf({
                expected,
                argumentText
              });
              return replacement === null ? null : fixer.replaceTextRange(range, replacement);
            }
          });
        }
      }
    });
  }
};
