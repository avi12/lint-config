import { findVariable, getStaticPropertyName, isDef, isThis } from "#template-lint/src/support/vue/ast/ast.js";
import { getComponentPropsFromOptions } from "#template-lint/src/support/vue/component/component-definitions.js";
import { findMutating, getMemberChaining } from "#template-lint/src/support/vue/component/component-options.js";
import {
  compositingVisitors,
  defineTemplateBodyVisitor,
  defineVueVisitor
} from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const GLOBALS_WHITE_LISTED = new Set([
  "Infinity",
  "undefined",
  "NaN",
  "isFinite",
  "isNaN",
  "parseFloat",
  "parseInt",
  "decodeURI",
  "decodeURIComponent",
  "encodeURI",
  "encodeURIComponent",
  "Math",
  "Number",
  "Date",
  "Array",
  "Object",
  "Boolean",
  "String",
  "RegExp",
  "Map",
  "Set",
  "JSON",
  "Intl",
  "BigInt"
]);
const SHALLOW_KINDS = new Set(["assignment", "update"]);

function getVExpressionContainer(node) {
  let current = node;
  while (current.type !== "VExpressionContainer") {
    current = current.parent;
  }

  return current;
}

function isVmReference(node) {
  if (node.type !== "Identifier") {
    return false;
  }

  const { parent } = node;
  const isPropertyName =
    (parent.type === "MemberExpression" && parent.property === node) ||
    (parent.type === "Property" && parent.key === node && !parent.computed);
  if (isPropertyName) {
    return false;
  }

  return getVExpressionContainer(node).references.some(
    reference => reference.variable === null && reference.id === node
  );
}

function withDefaultsTarget(node) {
  const { parent } = node;
  const isWithDefaults =
    parent?.type === "CallExpression" &&
    parent.arguments[0] === node &&
    parent.callee.type === "Identifier" &&
    parent.callee.name === "withDefaults";
  return isWithDefaults ? parent : node;
}

function* extractDefineVariableNames(context) {
  const { globalScope } = context.sourceCode.scopeManager;
  if (!globalScope) {
    return;
  }

  const moduleScope = globalScope.childScopes.find(scope => scope.type === "module");
  const variables = [...globalScope.variables, ...(moduleScope?.variables ?? [])];
  for (const variable of variables) {
    if (variable.defs.length > 0) {
      yield variable.name;
    }
  }
}

/** eslint-plugin-vue's `vue/no-mutating-props` */
export default {
  meta: {
    type: "suggestion",
    docs: {
      description: "disallow mutation of component props"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          shallowOnly: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unexpectedMutation: 'Unexpected mutation of "{{key}}" prop.'
    }
  },
  create(context) {
    const shallowOnly = context.options[0]?.shallowOnly ?? false;
    const propsMap = new Map();
    let vueObjectData = null;

    function report({ node, name }) {
      context.report({
        node,
        messageId: "unexpectedMutation",
        data: {
          key: name
        }
      });
    }

    function getPropertyNameText(node) {
      const name = getStaticPropertyName(node);
      if (name) {
        return name;
      }

      if (!node.computed) {
        return "?unknown?";
      }

      const expression = node.type === "Property" ? node.key : node.property;
      return `[${context.sourceCode.getText(expression)}]`;
    }

    function isShallowOnlyInvalid({ invalid, isRootProps }) {
      return !shallowOnly || (invalid.pathNodes.length === (isRootProps ? 1 : 0) && SHALLOW_KINDS.has(invalid.kind));
    }

    function verifyMutating({ props, name, isRootProps = false }) {
      const invalid = findMutating(props);
      if (
        invalid &&
        isShallowOnlyInvalid({
          invalid,
          isRootProps
        })
      ) {
        report({
          node: invalid.node,
          name
        });
      }
    }

    function* iteratePatternProperties({ param, path }) {
      if (!param) {
        return;
      }

      switch (param.type) {
        case "Identifier": {
          yield {
            node: param,
            path
          };
          break;
        }

        case "RestElement": {
          yield* iteratePatternProperties({
            param: param.argument,
            path
          });
          break;
        }

        case "AssignmentPattern": {
          yield* iteratePatternProperties({
            param: param.left,
            path
          });
          break;
        }

        case "ObjectPattern": {
          for (const property of param.properties) {
            if (property.type === "Property") {
              yield* iteratePatternProperties({
                param: property.value,
                path: [...path, getPropertyNameText(property)]
              });
            } else if (property.type === "RestElement") {
              yield* iteratePatternProperties({
                param: property.argument,
                path
              });
            }
          }

          break;
        }

        case "ArrayPattern": {
          for (const [index, element] of param.elements.entries()) {
            if (element) {
              yield* iteratePatternProperties({
                param: element,
                path: [...path, String(index)]
              });
            }
          }

          break;
        }

        default: {
          break;
        }
      }
    }

    function mutatedName({ invalid, path }) {
      if (path.length === 0) {
        return invalid.pathNodes.length === 0 ? null : getPropertyNameText(invalid.pathNodes[0]);
      }

      return invalid.pathNodes.length === 0 && invalid.kind !== "call" ? null : path[0];
    }

    function verifyPropVariable({ prop, path }) {
      const variable = findVariable({
        context,
        node: prop
      });
      if (!variable) {
        return;
      }

      for (const reference of variable.references) {
        if (!reference.isRead()) {
          continue;
        }

        const invalid = findMutating(reference.identifier);
        if (
          !invalid ||
          !isShallowOnlyInvalid({
            invalid,
            isRootProps: path.length === 0
          })
        ) {
          continue;
        }

        const name = mutatedName({
          invalid,
          path
        });
        if (name !== null) {
          report({
            node: invalid.node,
            name
          });
        }
      }
    }

    function templateMutationName(node) {
      const propsInfo = propsMap.get(vueObjectData.object);
      const nodes = getMemberChaining(node);
      const [first, second] = nodes;
      if (isVmReference(first)) {
        if (first.name === propsInfo.name) {
          const isTooDeep = shallowOnly && nodes.length > 2;
          return isTooDeep ? null : (second && getPropertyNameText(second)) || first.name;
        }

        const isTooDeep = shallowOnly && nodes.length > 1;
        return !isTooDeep && first.name && propsInfo.set.has(first.name) ? first.name : null;
      }

      const isThisMember = first.type === "ThisExpression" && !(shallowOnly && nodes.length > 2) && Boolean(second);
      if (!isThisMember) {
        return null;
      }

      const name = getStaticPropertyName(second);
      return name && propsInfo.set.has(name) ? name : null;
    }

    return compositingVisitors(
      {},
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(node, props) {
            const defineVariableNames = new Set(extractDefineVariableNames(context));
            const propsInfo = {
              name: "",
              set: new Set(
                props
                  .map(prop => prop.propName)
                  .filter(
                    propName =>
                      isDef(propName) && !GLOBALS_WHITE_LISTED.has(propName) && !defineVariableNames.has(propName)
                  )
              )
            };
            propsMap.set(node, propsInfo);
            vueObjectData = {
              type: "setup",
              object: node
            };
            const target = withDefaultsTarget(node);
            if (target.parent?.type !== "VariableDeclarator" || target.parent.init !== target) {
              return;
            }

            for (const { node: prop, path } of iteratePatternProperties({
              param: target.parent.id,
              path: []
            })) {
              if (path.length === 0) {
                propsInfo.name = prop.name;
              } else {
                propsInfo.set.add(prop.name);
              }

              verifyPropVariable({
                prop,
                path
              });
            }
          }
        }
      }),
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(node) {
            propsMap.set(node, {
              set: new Set(
                getComponentPropsFromOptions(node)
                  .map(prop => prop.propName)
                  .filter(isDef)
              )
            });
          },
          onVueObjectExit(node, { type }) {
            const isKept = vueObjectData && (vueObjectData.type === "export" || vueObjectData.type === "setup");
            if (type !== "instance" && !isKept) {
              vueObjectData = {
                type,
                object: node
              };
            }
          },
          onSetupFunctionEnter(node) {
            const [propsParam] = node.params;
            if (!propsParam || propsParam.type === "RestElement" || propsParam.type === "ArrayPattern") {
              return;
            }

            for (const { node: prop, path } of iteratePatternProperties({
              param: propsParam,
              path: []
            })) {
              verifyPropVariable({
                prop,
                path
              });
            }
          },
          "MemberExpression > :matches(Identifier, ThisExpression)"(node, { node: vueNode }) {
            if (
              !isThis({
                node,
                context
              })
            ) {
              return;
            }

            const member = node.parent;
            if (member.object !== node) {
              return;
            }

            const name = getStaticPropertyName(member);
            if (name && propsMap.get(vueNode).set.has(name)) {
              verifyMutating({
                props: member,
                name
              });
            }
          }
        }
      }),
      defineTemplateBodyVisitor({
        context,
        templateBodyVisitor: {
          "VExpressionContainer MemberExpression > ThisExpression"(node) {
            if (!vueObjectData) {
              return;
            }

            const member = node.parent;
            if (member.object !== node) {
              return;
            }

            const name = getStaticPropertyName(member);
            if (name && propsMap.get(vueObjectData.object).set.has(name)) {
              verifyMutating({
                props: member,
                name
              });
            }
          },
          "VExpressionContainer Identifier"(node) {
            const isVmIdentifier = Boolean(vueObjectData) && isVmReference(node);
            if (!isVmIdentifier) {
              return;
            }

            const propsInfo = propsMap.get(vueObjectData.object);
            const isRootProps = propsInfo.name === node.name;
            const { parent } = node;
            const name =
              (isRootProps && parent.type === "MemberExpression" && getStaticPropertyName(parent)) || node.name;
            const isProp = Boolean(name) && (isRootProps || propsInfo.set.has(name));
            if (isProp) {
              verifyMutating({
                props: node,
                name,
                isRootProps
              });
            }
          },
          "VAttribute[directive=true]:matches([key.name.name='model'], [key.name.name='bind']) VExpressionContainer > *"(
            node
          ) {
            if (!vueObjectData) {
              return;
            }

            let attribute = node.parent;
            while (attribute && attribute.type !== "VAttribute") {
              attribute = attribute.parent;
            }

            const isPlainBind =
              attribute?.directive &&
              attribute.key.name.name === "bind" &&
              attribute.key.modifiers.every(modifier => modifier.name !== "sync");
            if (isPlainBind) {
              return;
            }

            const name = templateMutationName(node);
            if (name) {
              report({
                node,
                name
              });
            }
          }
        }
      })
    );
  }
};
