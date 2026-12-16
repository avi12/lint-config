import { iterateProperties } from "#template-lint/src/support/vue/component/component-options.js";
import {
  compositingVisitors,
  defineTemplateBodyVisitor,
  executeOnVue,
  isScriptSetup
} from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const GROUP_NAMES = new Set(["props", "computed", "data", "asyncData", "methods", "setup"]);

function addDeclaredNames({ scope, names }) {
  for (const variable of scope.variables) {
    if (variable.defs.length > 0) {
      names.add(variable.name);
    }
  }
}

/** eslint-plugin-vue's `vue/no-template-shadow` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow variable declarations from shadowing variables declared in the outer scope",
      categories: ["vue3-strongly-recommended", "vue2-strongly-recommended"],
      url: "https://eslint.vuejs.org/rules/no-template-shadow.html"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          allow: {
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
      alreadyDeclaredInUpperScope: "Variable '{{name}}' is already declared in the upper scope."
    }
  },
  create(context) {
    const allowed = context.options[0]?.allow ?? [];
    const jsVars = new Set();
    let scopeStack = null;
    const scriptSetupNames = {
      Program() {
        const { globalScope } = context.sourceCode.scopeManager;
        if (!globalScope) {
          return;
        }

        addDeclaredNames({
          scope: globalScope,
          names: jsVars
        });
        const moduleScope = globalScope.childScopes.find(scope => scope.type === "module");
        if (moduleScope) {
          addDeclaredNames({
            scope: moduleScope,
            names: jsVars
          });
        }
      }
    };
    return compositingVisitors(
      isScriptSetup(context) ? scriptSetupNames : {},
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(_node, props) {
            for (const { propName } of props) {
              if (propName) {
                jsVars.add(propName);
              }
            }
          }
        }
      }),
      executeOnVue({
        context,
        callback(objectNode) {
          for (const { name } of iterateProperties({
            node: objectNode,
            groups: GROUP_NAMES
          })) {
            jsVars.add(name);
          }
        }
      }),
      defineTemplateBodyVisitor({
        context,
        templateBodyVisitor: {
          VElement(node) {
            scopeStack = {
              parent: scopeStack,
              nodes: scopeStack ? [...scopeStack.nodes] : []
            };
            for (const { id } of node.variables) {
              const { name } = id;
              if (allowed.includes(name)) {
                continue;
              }

              const isShadowing = scopeStack.nodes.some(variable => variable.name === name) || jsVars.has(name);
              if (!isShadowing) {
                scopeStack.nodes.push(id);
                continue;
              }

              context.report({
                node: id,
                loc: id.loc,
                messageId: "alreadyDeclaredInUpperScope",
                data: {
                  name
                }
              });
            }
          },
          "VElement:exit"() {
            scopeStack &&= scopeStack.parent;
          }
        }
      })
    );
  }
};
