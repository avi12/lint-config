import { hasInvalidEOF } from "#template-lint/src/support/vue/ast/ast.js";
import { getChecker, getExactConverter, pascalCase } from "#template-lint/src/support/vue/ast/casing.js";
import { isRegExp, toRegExpGroupMatcher } from "#template-lint/src/support/vue/ast/regexp.js";
import {
  defineTemplateBodyVisitor,
  executeOnVue,
  getRegisteredComponents,
  isScriptSetup
} from "#template-lint/src/support/vue/component/visitors.js";
import {
  isHtmlElementNode,
  isHtmlWellKnownElementName,
  isMathElementNode,
  isMathWellKnownElementName,
  isSvgElementNode,
  isSvgWellKnownElementName,
  isVueBuiltInElementName
} from "#template-lint/src/support/vue/template/elements.js";

const ALLOWED_CASE_OPTIONS = ["PascalCase", "kebab-case"];
const DEFAULT_CASE = "PascalCase";

function isTypeOnlyImport(variable) {
  return (
    variable.defs.length > 0 &&
    variable.defs.every(
      definition =>
        definition.type === "ImportBinding" &&
        (definition.parent.importKind === "type" ||
          (definition.node.type === "ImportSpecifier" && definition.node.importKind === "type"))
    )
  );
}

function getComponentName(rawName) {
  return rawName.split(".", 1)[0];
}

function isKnownElement(node) {
  const isInKnownNamespace = isHtmlElementNode(node) || isSvgElementNode(node) || isMathElementNode(node);
  return (
    !isInKnownNamespace ||
    isHtmlWellKnownElementName(node.rawName) ||
    isSvgWellKnownElementName(node.rawName) ||
    isMathWellKnownElementName(node.rawName) ||
    isVueBuiltInElementName(node.rawName)
  );
}

/** eslint-plugin-vue's `vue/component-name-in-template-casing`: component tag casing in the template */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "enforce specific casing for the component naming style in template"
    },
    fixable: "code",
    schema: [
      { enum: ALLOWED_CASE_OPTIONS },
      {
        type: "object",
        properties: {
          globals: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          },
          ignores: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          },
          registeredComponentsOnly: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      incorrectCase: 'Component name "{{name}}" is not {{caseType}}.'
    }
  },
  create(context) {
    const [caseOption, options = {}] = context.options;
    const caseType = ALLOWED_CASE_OPTIONS.includes(caseOption) ? caseOption : DEFAULT_CASE;
    const isIgnored = toRegExpGroupMatcher(options.ignores);
    const globals = options.globals || [];
    const globalStrings = globals.filter(global => !isRegExp(global));
    const isGlobalPattern = toRegExpGroupMatcher(globals.filter(isRegExp));
    const shouldCheckRegisteredComponentsOnly = options.registeredComponentsOnly !== false;
    const tokens = context.sourceCode.parserServices.getTemplateBodyTokenStore?.();
    const registeredComponents = new Set(globalStrings.map(pascalCase));
    const globalScope = isScriptSetup(context) ? context.sourceCode.scopeManager.globalScope : null;
    const moduleScope = globalScope?.childScopes.find(scope => scope.type === "module");
    for (const variable of moduleScope?.variables ?? []) {
      if (!isTypeOnlyImport(variable)) {
        registeredComponents.add(variable.name);
      }
    }

    function isVerifyTarget(node) {
      if (isIgnored(node.rawName) || isKnownElement(node)) {
        return false;
      }

      if (!shouldCheckRegisteredComponentsOnly) {
        return true;
      }

      return registeredComponents.has(pascalCase(getComponentName(node.rawName))) || isGlobalPattern(node.rawName);
    }

    let isEOFInvalid = false;
    return defineTemplateBodyVisitor({
      context,
      templateBodyVisitor: {
        VElement(node) {
          const isSkipped = isEOFInvalid || !isVerifyTarget(node);
          if (isSkipped) {
            return;
          }

          const name = node.rawName;
          const componentName = getComponentName(name);
          if (getChecker(caseType)(componentName)) {
            return;
          }

          const open = tokens.getFirstToken(node.startTag);
          const casingName = getExactConverter(caseType)(componentName) + name.slice(componentName.length);
          context.report({
            node: open,
            loc: open.loc,
            messageId: "incorrectCase",
            data: {
              name,
              caseType
            },
            *fix(fixer) {
              yield fixer.replaceText(open, `<${casingName}`);
              const { endTag } = node;
              if (endTag) {
                yield fixer.replaceText(tokens.getFirstToken(endTag), `</${casingName}`);
              }
            }
          });
        }
      },
      scriptVisitor: {
        Program(node) {
          isEOFInvalid = hasInvalidEOF(node);
        },
        ...(shouldCheckRegisteredComponentsOnly
          ? executeOnVue({
              context,
              callback(object) {
                for (const component of getRegisteredComponents(object)) {
                  registeredComponents.add(component.name);
                }
              }
            })
          : {})
      }
    });
  }
};
