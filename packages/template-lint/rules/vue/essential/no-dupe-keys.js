import {
  findVariable,
  getStaticPropertyName,
  isInRange,
  skipChainExpression,
  skipTSAsExpression
} from "#template-lint/src/support/vue/ast/ast.js";
import { iterateProperties } from "#template-lint/src/support/vue/component/component-options.js";
import { compositingVisitors, executeOnVue } from "#template-lint/src/support/vue/component/visitors.js";
import { defineScriptSetupVisitor } from "#template-lint/src/support/vue/script-setup/script-setup.js";

const GROUP_NAMES = ["props", "computed", "data", "methods", "setup"];

function getPropsPattern(node) {
  let target = node;
  const isWithDefaults =
    target.parent?.type === "CallExpression" &&
    target.parent.arguments[0] === target &&
    target.parent.callee.type === "Identifier" &&
    target.parent.callee.name === "withDefaults";
  if (isWithDefaults) {
    target = target.parent;
  }

  return target.parent?.type === "VariableDeclarator" && target.parent.init === target ? target.parent.id : null;
}

function isInsideInitializer({ node, references }) {
  const { init } = node;
  return (
    init !== null &&
    references.some(id =>
      isInRange({
        rangeOrNode: init,
        target: id
      })
    )
  );
}

function getAliasedPropName({ node, propReferences }) {
  const expression = skipChainExpression(skipTSAsExpression(node));
  if (expression.type === "MemberExpression") {
    return propReferences.includes(skipTSAsExpression(expression.object)) ? getStaticPropertyName(expression) : null;
  }

  const isToRef =
    expression.type === "CallExpression" &&
    expression.callee.type === "Identifier" &&
    expression.callee.name === "toRef" &&
    propReferences.includes(expression.arguments[0]);
  if (!isToRef) {
    return null;
  }

  const key = expression.arguments[1];
  return key?.type === "Literal" && typeof key.value === "string" ? key.value : null;
}

function isPropsObject({ node, propReferences }) {
  return (
    propReferences.includes(node) ||
    (node.type === "CallExpression" &&
      node.callee.type === "Identifier" &&
      node.callee.name === "toRefs" &&
      propReferences.includes(node.arguments[0]))
  );
}

function aliasesOtherProp({ node, propName, propReferences }) {
  const { init } = node;
  if (!init) {
    return false;
  }

  if (node.id.type === "Identifier" && node.id.name === propName) {
    const aliased = getAliasedPropName({
      node: init,
      propReferences
    });
    return aliased !== null && aliased !== propName;
  }

  const isPropsPattern =
    node.id.type === "ObjectPattern" &&
    isPropsObject({
      node: init,
      propReferences
    });
  if (!isPropsPattern) {
    return false;
  }

  for (const property of node.id.properties) {
    if (property.type !== "Property") {
      continue;
    }

    const value = property.value.type === "AssignmentPattern" ? property.value.left : property.value;
    if (value.type !== "Identifier" || value.name !== propName) {
      continue;
    }

    const key = getStaticPropertyName(property);
    return key !== null && key !== propName;
  }

  return false;
}

function collectRenamedProps(pattern) {
  const renamedProps = new Set();
  if (pattern?.type !== "ObjectPattern") {
    return renamedProps;
  }

  for (const property of pattern.properties) {
    const isRenamed =
      property.type === "Property" &&
      property.key.type === "Identifier" &&
      property.value.type === "Identifier" &&
      property.key.name !== property.value.name;
    if (isRenamed) {
      renamedProps.add(property.key.name);
    }
  }

  return renamedProps;
}

/** eslint-plugin-vue's `vue/no-dupe-keys` */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow duplication of field names"
    },
    fixable: null,
    schema: [
      {
        type: "object",
        properties: {
          groups: {
            type: "array",
            items: {
              type: "string"
            }
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      duplicateKey: "Duplicate key '{{name}}'. May cause name collision in script or template tag."
    }
  },
  create(context) {
    const groups = new Set([...GROUP_NAMES, ...(context.options[0]?.groups ?? [])]);
    let propReferences = [];
    const propNames = new Set();
    const models = [];
    const reportedDeclarations = new Set();

    function extractReferences(node) {
      switch (node.type) {
        case "Identifier": {
          const variable = findVariable({
            context,
            node
          });
          return variable ? variable.references.map(reference => reference.identifier) : [];
        }

        case "ObjectPattern": {
          return node.properties.flatMap(property =>
            extractReferences(property.type === "Property" ? property.value : property)
          );
        }

        case "AssignmentPattern": {
          return extractReferences(node.left);
        }

        case "RestElement": {
          return extractReferences(node.argument);
        }

        default: {
          return [];
        }
      }
    }

    function reportDeclaration({ variable, name }) {
      context.report({
        node: variable.defs[0].node,
        messageId: "duplicateKey",
        data: {
          name
        }
      });
    }

    function verifyModel({ node, model, usedNames }) {
      const name = model.name.modelName;
      if (usedNames.has(name)) {
        if (!reportedDeclarations.has(node.parent)) {
          context.report({
            node: model.name.node || node,
            messageId: "duplicateKey",
            data: {
              name
            }
          });
        }

        return;
      }

      usedNames.add(name);
      const variable = findVariable({
        context,
        node,
        name
      });
      if (!variable || variable.defs.length === 0) {
        return;
      }

      const modelPattern = getPropsPattern(node);
      const modelReferences = [...propReferences, ...(modelPattern ? extractReferences(modelPattern) : []), node];
      const isOwnDeclaration = variable.defs.some(
        definition =>
          definition.type === "Variable" &&
          isInsideInitializer({
            node: definition.node,
            references: modelReferences
          })
      );
      if (!isOwnDeclaration) {
        reportDeclaration({
          variable,
          name
        });
      }
    }

    return compositingVisitors(
      executeOnVue({
        context,
        callback(componentObject) {
          const usedNames = new Set();
          for (const property of iterateProperties({
            node: componentObject,
            groups
          })) {
            if (usedNames.has(property.name)) {
              context.report({
                node: property.node,
                messageId: "duplicateKey",
                data: {
                  name: property.name
                }
              });
            }

            usedNames.add(property.name);
          }
        }
      }),
      defineScriptSetupVisitor({
        context,
        visitor: {
          onDefinePropsEnter(node, props) {
            const propsNode = getPropsPattern(node);
            propReferences = [...(propsNode ? extractReferences(propsNode) : []), node];
            const renamedProps = collectRenamedProps(propsNode);
            for (const { propName } of props) {
              if (!propName) {
                continue;
              }

              propNames.add(propName);

              if (renamedProps.has(propName)) {
                continue;
              }

              const variable = findVariable({
                context,
                node,
                name: propName
              });
              const isSkipped =
                !variable ||
                variable.defs.length === 0 ||
                variable.defs.some(
                  definition =>
                    definition.type === "Variable" &&
                    !aliasesOtherProp({
                      node: definition.node,
                      propName,
                      propReferences
                    }) &&
                    isInsideInitializer({
                      node: definition.node,
                      references: propReferences
                    })
                );
              if (isSkipped) {
                continue;
              }

              reportedDeclarations.add(variable.defs[0].node);
              reportDeclaration({
                variable,
                name: propName
              });
            }
          },
          onDefineModelEnter(node, model) {
            models.push({
              node,
              model
            });
          },
          "Program:exit"() {
            const usedNames = new Set(propNames);
            for (const { node, model } of models) {
              verifyModel({
                node,
                model,
                usedNames
              });
            }
          }
        }
      })
    );
  }
};
