import { getStaticValue } from "@eslint-community/eslint-utils";

import {
  findProperty,
  findVariable,
  getScope,
  getStaticPropertyName,
  isThis
} from "#template-lint/src/support/vue/ast/ast.js";
import { isInExportDefault } from "#template-lint/src/support/vue/component/component-definitions.js";
import { iterateProperties } from "#template-lint/src/support/vue/component/component-options.js";
import {
  compositingVisitors,
  defineTemplateBodyVisitor,
  defineVueVisitor
} from "#template-lint/src/support/vue/component/visitors.js";

const GROUPS = new Set(["data", "props", "computed", "methods"]);
const NATIVE_NOT_FUNCTION_TYPES = new Set(["String", "Number", "BigInt", "Boolean", "Object", "Array", "Symbol"]);
const NON_FUNCTION_EXPRESSION_TYPES = new Set([
  "ObjectExpression",
  "ArrayExpression",
  "Literal",
  "TemplateLiteral",
  "BinaryExpression",
  "UnaryExpression",
  "UpdateExpression"
]);

function resolvedExpressions({ context, node }) {
  const resolvedMap = new Map();
  return resolve(node);

  function resolve(target) {
    let resolved = resolvedMap.get(target);
    if (!resolved) {
      resolved = new Set();
      resolvedMap.set(target, resolved);
      for (const expression of extract(target)) {
        resolved.add(expression);
      }
    }

    if (resolved.size === 0) {
      resolved.add(target);
    }

    return resolved;
  }

  function* extract(target) {
    if (target.type === "ConditionalExpression") {
      yield* resolve(target.consequent);
      yield* resolve(target.alternate);
      return;
    }

    if (target.type === "LogicalExpression") {
      yield* resolve(target.left);
      yield* resolve(target.right);
      return;
    }

    if (target.type !== "Identifier") {
      return;
    }

    const variable = findVariable({
      context,
      node: target
    });
    for (const { identifier } of variable?.references ?? []) {
      const { parent } = identifier;
      if (parent.type === "VariableDeclarator") {
        const isInitialized = parent.id === identifier && parent.init;
        if (isInitialized) {
          yield* resolve(parent.init);
        }

        continue;
      }

      const isAssigned = parent.type === "AssignmentExpression" && parent.left === identifier;
      if (isAssigned) {
        yield* resolve(parent.right);
      }
    }
  }
}

function getPropTypesFromTypeExpression({ context, typeExpression }) {
  if (typeExpression.type === "Identifier") {
    return [typeExpression.name];
  }

  if (typeExpression.type !== "ArrayExpression") {
    return null;
  }

  const types = [];
  for (const element of typeExpression.elements) {
    if (!element) {
      continue;
    }

    if (element.type === "SpreadElement") {
      return null;
    }

    for (const elementExpression of resolvedExpressions({
      context,
      node: element
    })) {
      if (elementExpression.type !== "Identifier") {
        return null;
      }

      types.push(elementExpression.name);
    }
  }

  return types;
}

function getPropTypesFromExpression({ context, expression }) {
  let typeExpressions = [expression];
  if (expression.type === "ObjectExpression") {
    const type = findProperty({
      node: expression,
      name: "type"
    });
    if (type === null) {
      return null;
    }

    typeExpressions = resolvedExpressions({
      context,
      node: type.value
    });
  }

  const result = [];
  for (const typeExpression of typeExpressions) {
    const types = getPropTypesFromTypeExpression({
      context,
      typeExpression
    });
    if (types === null) {
      return null;
    }

    result.push(...types);
  }

  return result;
}

function getComponentPropsTypes({ context, property }) {
  const result = [];
  for (const expression of resolvedExpressions({
    context,
    node: property.property.value
  })) {
    const types = getPropTypesFromExpression({
      context,
      expression
    });
    if (types === null) {
      return null;
    }

    result.push(...types);
  }

  return result;
}

function canBeFunction({ context, node }) {
  for (const expression of resolvedExpressions({
    context,
    node
  })) {
    const isNotFunction =
      NON_FUNCTION_EXPRESSION_TYPES.has(expression.type) ||
      (expression.type === "ConditionalExpression" &&
        !canBeFunction({
          context,
          node: expression.consequent
        }) &&
        !canBeFunction({
          context,
          node: expression.alternate
        }));
    if (isNotFunction) {
      continue;
    }

    const evaluated = getStaticValue(
      expression,
      getScope({
        context,
        currentNode: expression
      })
    );
    if (!evaluated || typeof evaluated.value === "function") {
      return true;
    }
  }

  return false;
}

function createFunctionData({ name, kind, node }) {
  return {
    name,
    kind,
    node,
    returnValues: [],
    cachedMaybeReturnFunction: null
  };
}

function createComponent({ node, context, upper }) {
  const maybeFunctions = new Map();
  const functions = [];
  const callMembers = [];
  const cachedMaybeFunctionExpressions = new Map();
  const component = {
    node,
    upper,
    callMembers,
    verifyCallMember,
    verifyComponent,
    addReturnStatement
  };

  function processFunction({ name, value, kind }) {
    if (value.type !== "FunctionExpression" && value.type !== "ArrowFunctionExpression") {
      return;
    }

    const data = createFunctionData({
      name,
      kind,
      node: value
    });
    if (value.type === "ArrowFunctionExpression" && value.expression) {
      data.returnValues.push(value.body);
    }

    functions.push(data);
  }

  function collectProperty(property) {
    const { groupName, name } = property;
    if (groupName === "data") {
      maybeFunctions.set(
        name,
        canBeFunction({
          context,
          node: property.property.value
        })
      );
    } else if (groupName === "props") {
      const types = getComponentPropsTypes({
        context,
        property
      });
      maybeFunctions.set(name, !types || types.some(type => !NATIVE_NOT_FUNCTION_TYPES.has(type)));
    } else if (groupName === "computed") {
      let { value } = property.property;
      const getter =
        value.type === "ObjectExpression"
          ? findProperty({
              node: value,
              name: "get"
            })
          : null;
      if (getter) {
        ({ value } = getter);
      }

      processFunction({
        name,
        value,
        kind: "computed"
      });
    } else if (groupName === "methods") {
      processFunction({
        name,
        value: property.property.value,
        kind: "methods"
      });
      maybeFunctions.set(name, true);
    }
  }

  function maybeReturnFunction(data) {
    if (data.cachedMaybeReturnFunction !== null) {
      return data.cachedMaybeReturnFunction;
    }

    data.cachedMaybeReturnFunction = true;
    data.cachedMaybeReturnFunction = data.returnValues.some(
      returnValue => returnValue && maybeFunctionExpression(returnValue)
    );
    return data.cachedMaybeReturnFunction;
  }

  function maybeFunctionProperty(name) {
    const cached = maybeFunctions.get(name);
    if (cached !== undefined) {
      return cached;
    }

    maybeFunctions.set(name, true);
    const data = functions.find(entry => entry.name === name);
    const result = data?.kind === "computed" ? maybeReturnFunction(data) : true;
    maybeFunctions.set(name, result);
    return result;
  }

  function expressionCouldBeFunction(expression) {
    if (expression.type === "MemberExpression") {
      const name = isThis({
        node: expression.object,
        context
      })
        ? getStaticPropertyName(expression)
        : null;
      return !name || maybeFunctionProperty(name);
    }

    if (expression.type === "CallExpression") {
      const { callee } = expression;
      const isThisCall =
        callee.type === "MemberExpression" &&
        isThis({
          node: callee.object,
          context
        });
      const name = isThisCall ? getStaticPropertyName(callee) : null;
      const data = isThisCall ? functions.find(entry => entry.name === name) : null;
      return data?.kind !== "methods" || maybeReturnFunction(data);
    }

    if (expression.type === "ConditionalExpression") {
      return maybeFunctionExpression(expression.consequent) || maybeFunctionExpression(expression.alternate);
    }

    return true;
  }

  function maybeFunctionExpression(target) {
    const cached = cachedMaybeFunctionExpressions.get(target);
    if (cached !== undefined) {
      return cached;
    }

    cachedMaybeFunctionExpressions.set(target, true);
    let result = false;
    for (const expression of resolvedExpressions({
      context,
      node: target
    })) {
      const isCandidate =
        canBeFunction({
          context,
          node: expression
        }) && expressionCouldBeFunction(expression);
      if (isCandidate) {
        result = true;
        break;
      }
    }

    cachedMaybeFunctionExpressions.set(target, result);
    return result;
  }

  function addReturnStatement({ scopeFunction, returnNode }) {
    const data = functions.find(entry => entry.node === scopeFunction);
    data?.returnValues.push(returnNode.argument);
  }

  function verifyCallMember(call) {
    const data = functions.find(entry => entry.name === call.name && entry.kind === "computed");
    if (!data || maybeReturnFunction(data)) {
      return;
    }

    const prefix = call.node.callee.type === "MemberExpression" ? "this." : "";
    context.report({
      node: call.node,
      messageId: "unexpected",
      data: {
        likeProperty: `${prefix}${call.name}`,
        likeMethod: `${prefix}${call.name}()`
      }
    });
  }

  function verifyComponent() {
    for (const call of callMembers) {
      verifyCallMember(call);
    }
  }

  for (const property of iterateProperties({
    node,
    groups: GROUPS
  })) {
    if (property.type !== "array") {
      collectProperty(property);
    }
  }

  return component;
}

/** eslint-plugin-vue's `vue/no-use-computed-property-like-method`: calling a computed property that is no function */
export default {
  meta: {
    type: "problem",
    docs: {
      description: "disallow use computed property like method",
      categories: ["vue3-essential", "vue2-essential"]
    },
    fixable: null,
    schema: [],
    messages: {
      unexpected: "Use {{ likeProperty }} instead of {{ likeMethod }}."
    }
  },
  create(context) {
    let scopeStack = null;
    let componentStack = null;
    let templateComponent = null;
    return compositingVisitors(
      {},
      defineVueVisitor({
        context,
        visitor: {
          onVueObjectEnter(node) {
            componentStack = createComponent({
              node,
              context,
              upper: componentStack
            });

            const isTemplateComponent = !templateComponent && isInExportDefault(node);
            if (isTemplateComponent) {
              templateComponent = componentStack;
            }
          },
          onVueObjectExit() {
            if (!componentStack) {
              return;
            }

            componentStack.verifyComponent();
            componentStack = componentStack.upper;
          },
          ":function"(node) {
            scopeStack = {
              upper: scopeStack,
              scopeNode: node
            };
          },
          ReturnStatement(node) {
            if (scopeStack && componentStack) {
              componentStack.addReturnStatement({
                scopeFunction: scopeStack.scopeNode,
                returnNode: node
              });
            }
          },
          ":function:exit"() {
            scopeStack &&= scopeStack.upper;
          },
          "ThisExpression, Identifier"(node) {
            const member = node.parent;
            const isCalledMember =
              member.type === "MemberExpression" &&
              member.object === node &&
              member.parent.type === "CallExpression" &&
              member.parent.callee === member;
            const isComponentCall =
              componentStack &&
              isCalledMember &&
              isThis({
                node,
                context
              });
            if (!isComponentCall) {
              return;
            }

            const name = getStaticPropertyName(member);
            if (name) {
              componentStack.callMembers.push({
                name,
                node: member.parent
              });
            }
          }
        }
      }),
      defineTemplateBodyVisitor({
        context,
        templateBodyVisitor: {
          VExpressionContainer(node) {
            if (!templateComponent) {
              return;
            }

            for (const reference of node.references) {
              const { id } = reference;
              const isCall =
                (reference.variable ?? null) === null && id.parent.type === "CallExpression" && id.parent.callee === id;
              if (isCall) {
                templateComponent.verifyCallMember({
                  name: id.name,
                  node: id.parent
                });
              }
            }
          }
        }
      })
    );
  }
};
