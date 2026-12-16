import { camelCase, isKebabCase } from "#template-lint/src/support/vue/ast/casing.js";
import { defineTemplateBodyVisitor } from "#template-lint/src/support/vue/component/visitors.js";

function kebabCaseToCamelCase(name) {
  return isKebabCase(name) ? camelCase(name) : name;
}

function isSameName(node) {
  const attributeName = node.key.argument.type === "VIdentifier" ? node.key.argument.rawName : null;
  const valueName = node.value?.expression?.type === "Identifier" ? node.value.expression.name : null;
  return (
    attributeName !== null &&
    valueName !== null &&
    kebabCaseToCamelCase(attributeName) === kebabCaseToCamelCase(valueName)
  );
}

function isVBindSameNameShorthand(node) {
  return (
    node.directive &&
    node.key.name.name === "bind" &&
    node.value?.expression?.type === "Identifier" &&
    node.key.range[0] <= node.value.range[0] &&
    node.value.range[1] <= node.key.range[1]
  );
}

function getCutStart(key) {
  return (key.modifiers.at(-1) ?? key.argument).range[1];
}

/** eslint-plugin-vue's `vue/v-bind-style` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce `v-bind` directive style",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/v-bind-style.html"
    },
    fixable: "code",
    schema: [
      {
        enum: ["shorthand", "longform"]
      },
      {
        type: "object",
        properties: {
          sameNameShorthand: {
            enum: ["always", "never", "ignore"]
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      expectedLonghand: "Expected 'v-bind' before ':'.",
      unexpectedLonghand: "Unexpected 'v-bind' before ':'.",
      expectedLonghandForProp: "Expected 'v-bind:' instead of '.'.",
      expectedShorthand: "Expected same-name shorthand.",
      unexpectedShorthand: "Unexpected same-name shorthand."
    }
  },
  create(context) {
    const shouldPreferShorthand = context.options[0] !== "longform";
    const sameNameShorthand = context.options[1]?.sameNameShorthand || "ignore";
    function checkAttributeStyle(node) {
      const isShorthandProp = node.key.name.rawName === ".";
      const isShorthand = node.key.name.rawName === ":" || isShorthandProp;
      if (isShorthand === shouldPreferShorthand) {
        return;
      }

      let messageId = "expectedLonghand";
      if (shouldPreferShorthand) {
        messageId = "unexpectedLonghand";
      } else if (isShorthandProp) {
        messageId = "expectedLonghandForProp";
      }

      context.report({
        node,
        loc: node.loc,
        messageId,
        *fix(fixer) {
          if (shouldPreferShorthand) {
            yield fixer.remove(node.key.name);
            return;
          }

          yield fixer.insertTextBefore(node, "v-bind");

          if (!isShorthandProp) {
            return;
          }

          yield fixer.replaceText(node.key.name, ":");
          const [modifier] = node.key.modifiers;
          if (modifier.name === "prop" && modifier.rawName === "") {
            yield fixer.insertTextBefore(modifier, ".prop");
          }
        }
      });
    }

    function checkAttributeSameName(node) {
      const isIgnored = sameNameShorthand === "ignore" || !isSameName(node);
      if (isIgnored) {
        return;
      }

      const isPreferShorthand = sameNameShorthand === "always";
      if (isVBindSameNameShorthand(node) === isPreferShorthand) {
        return;
      }

      context.report({
        node,
        loc: node.loc,
        messageId: isPreferShorthand ? "expectedShorthand" : "unexpectedShorthand",
        *fix(fixer) {
          if (isPreferShorthand) {
            yield fixer.removeRange([getCutStart(node.key), node.range[1]]);
            return;
          }

          if (node.key.argument.type === "VIdentifier") {
            yield fixer.insertTextAfter(node, `="${kebabCaseToCamelCase(node.key.argument.rawName)}"`);
          }
        }
      });
    }

    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        "VAttribute[directive=true][key.name.name='bind'][key.argument!=null]"(node) {
          checkAttributeSameName(node);
          checkAttributeStyle(node);
        }
      }
    });
  }
};
