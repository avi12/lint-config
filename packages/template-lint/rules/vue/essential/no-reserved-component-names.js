import { findProperty, getStringLiteralValue, isStringLiteral } from "#template-lint/src/support/vue/ast/ast.js";
import { capitalize, pascalCase } from "#template-lint/src/support/vue/ast/casing.js";
import { executeOnCallVueComponent } from "#template-lint/src/support/vue/component/component-executors.js";
import {
  compositingVisitors,
  executeOnVue,
  getRegisteredComponents
} from "#template-lint/src/support/vue/component/visitors.js";
import { HTML_ELEMENT_NAMES, SVG_ELEMENT_NAMES } from "#template-lint/src/support/vue/data/element-names.js";
import {
  DEPRECATED_HTML_ELEMENT_NAMES,
  VUE2_BUILTIN_COMPONENT_NAMES,
  VUE3_BUILTIN_COMPONENT_NAMES
} from "#template-lint/src/support/vue/data/reserved-names.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const KEBAB_CASE_ELEMENTS = [
  "annotation-xml",
  "color-profile",
  "font-face",
  "font-face-src",
  "font-face-uri",
  "font-face-format",
  "font-face-name",
  "missing-glyph"
];
const LOWERCASE = /^[a-z]*$/u;
const RESERVED_NAMES_IN_OTHERS = new Set([
  ...DEPRECATED_HTML_ELEMENT_NAMES,
  ...KEBAB_CASE_ELEMENTS,
  ...SVG_ELEMENT_NAMES
]);
const CAPITALIZED_RESERVED_NAMES_IN_HTML = new Set([...HTML_ELEMENT_NAMES].map(capitalize));
const CAPITALIZED_RESERVED_NAMES_IN_OTHERS = new Set([
  ...[...DEPRECATED_HTML_ELEMENT_NAMES].map(capitalize),
  ...KEBAB_CASE_ELEMENTS.map(pascalCase),
  ...[...SVG_ELEMENT_NAMES].filter(name => LOWERCASE.test(name)).map(capitalize)
]);
const COMPONENT_CALL_ARGUMENTS = 2;

/** eslint-plugin-vue's `vue/no-reserved-component-names`: component names HTML, SVG or Vue already use */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow the use of reserved names in component definitions",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          disallowVueBuiltInComponents: {
            type: "boolean"
          },
          disallowVue3BuiltInComponents: {
            type: "boolean"
          },
          htmlElementCaseSensitive: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      reserved: 'Name "{{name}}" is reserved.',
      reservedInHtml: 'Name "{{name}}" is reserved in HTML.',
      reservedInVue: 'Name "{{name}}" is reserved in Vue.js.',
      reservedInVue3: 'Name "{{name}}" is reserved in Vue.js 3.x.'
    }
  },
  create(context) {
    const options = context.options[0] ?? {};
    const shouldDisallowVueBuiltInComponents = options.disallowVueBuiltInComponents === true;
    const shouldDisallowVue3BuiltInComponents = options.disallowVue3BuiltInComponents === true;
    const isHtmlElementCaseSensitive = options.htmlElementCaseSensitive === true;

    function isReservedInHtml(name) {
      return (
        HTML_ELEMENT_NAMES.has(name) || (!isHtmlElementCaseSensitive && CAPITALIZED_RESERVED_NAMES_IN_HTML.has(name))
      );
    }

    function isReserved(name) {
      return (
        isReservedInHtml(name) ||
        RESERVED_NAMES_IN_OTHERS.has(name) ||
        (!isHtmlElementCaseSensitive && CAPITALIZED_RESERVED_NAMES_IN_OTHERS.has(name)) ||
        (shouldDisallowVueBuiltInComponents && VUE2_BUILTIN_COMPONENT_NAMES.has(name)) ||
        (shouldDisallowVue3BuiltInComponents && VUE3_BUILTIN_COMPONENT_NAMES.has(name))
      );
    }

    function getMessageId(name) {
      if (isReservedInHtml(name)) {
        return "reservedInHtml";
      }

      if (VUE2_BUILTIN_COMPONENT_NAMES.has(name)) {
        return "reservedInVue";
      }

      return VUE3_BUILTIN_COMPONENT_NAMES.has(name) ? "reservedInVue3" : "reserved";
    }

    function report({ node, name }) {
      context.report({
        node,
        messageId: getMessageId(name),
        data: {
          name
        }
      });
    }

    function reportIfInvalid(node) {
      const name = getStringLiteralValue({ node });
      if (name !== null && isReserved(name)) {
        report({
          node,
          name
        });
      }
    }

    function reportNameProperty(object) {
      const nameProperty = findProperty({
        node: object,
        name: "name"
      });
      if (nameProperty && isStringLiteral(nameProperty.value)) {
        reportIfInvalid(nameProperty.value);
      }
    }

    return compositingVisitors(
      executeOnCallVueComponent(node => {
        const [argument] = node.arguments;
        const isNamedCall = node.arguments.length === COMPONENT_CALL_ARGUMENTS && isStringLiteral(argument);
        if (isNamedCall) {
          reportIfInvalid(argument);
        }
      }),
      executeOnVue({
        context,
        callback(object) {
          for (const { node, name } of getRegisteredComponents(object)) {
            if (isReserved(name)) {
              report({
                node,
                name
              });
            }
          }

          reportNameProperty(object);
        }
      }),
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefineOptionsEnter(node) {
            const [definition] = node.arguments;
            if (definition?.type === "ObjectExpression") {
              reportNameProperty(definition);
            }
          }
        }
      })
    );
  }
};
