import {
  findProperty,
  getStaticPropertyName,
  getStringLiteralValue,
  isDef,
  isProperty,
  skipChainExpression,
  skipTSAsExpression
} from "#template-lint/src/support/vue/ast/ast.js";

const MUTATING_METHOD = /^(?:push|pop|shift|unshift|reverse|splice|sort|copyWithin|fill)$/u;

/** The property named `name` of a destructuring pattern, or null */
export function findAssignmentProperty({ pattern, name }) {
  return (
    pattern.properties.find(property => property.type === "Property" && getStaticPropertyName(property) === name) ??
    null
  );
}

function* iterateArrayExpression({ node, groupName }) {
  for (const item of node.elements) {
    const isLiteral = item?.type === "Literal" || item?.type === "TemplateLiteral";
    const name = isLiteral ? getStringLiteralValue({ node: item }) : null;
    if (name) {
      yield {
        type: "array",
        name,
        groupName,
        node: item
      };
    }
  }
}

function isSetterWithGetter({ node, item, name, usedGetters }) {
  if (item.kind !== "set") {
    return false;
  }

  return node.properties.some(other => {
    const isUnusedGetter = other.type === "Property" && other.kind === "get" && !usedGetters.has(other);
    const isPair = isUnusedGetter && getStaticPropertyName(other) === name;
    if (isPair) {
      usedGetters.add(other);
    }

    return isPair;
  });
}

function isStaticKey(key) {
  return key.type === "Identifier" || key.type === "Literal" || key.type === "TemplateLiteral";
}

function* iterateObjectExpression({ node, groupName }) {
  const usedGetters = new Set();
  for (const item of node.properties) {
    const name = item.type === "Property" && isStaticKey(item.key) ? getStaticPropertyName(item) : null;
    const isListed =
      Boolean(name) &&
      !isSetterWithGetter({
        node,
        item,
        name,
        usedGetters
      });
    if (isListed) {
      yield {
        type: "object",
        name,
        groupName,
        node: item.key,
        property: item
      };
    }
  }
}

function* iterateReturnedObjects({ statements, groupName }) {
  for (const item of statements) {
    const isObjectReturn = item.type === "ReturnStatement" && item.argument?.type === "ObjectExpression";
    if (isObjectReturn) {
      yield* iterateObjectExpression({
        node: item.argument,
        groupName
      });
    }
  }
}

function* iterateFunctionValue({ value, groupName }) {
  const { body } = value;
  if (body.type === "BlockStatement") {
    yield* iterateReturnedObjects({
      statements: body.body,
      groupName
    });
    return;
  }

  const isArrowObject = value.type === "ArrowFunctionExpression" && body.type === "ObjectExpression";
  if (isArrowObject) {
    yield* iterateObjectExpression({
      node: body,
      groupName
    });
  }
}

function* iteratePropertyValue({ value, groupName }) {
  if (value.type === "ArrayExpression") {
    yield* iterateArrayExpression({
      node: value,
      groupName
    });
    return;
  }

  if (value.type === "ObjectExpression") {
    yield* iterateObjectExpression({
      node: value,
      groupName
    });
    return;
  }

  const isFunction = value.type === "FunctionExpression" || value.type === "ArrowFunctionExpression";
  if (isFunction) {
    yield* iterateFunctionValue({
      value,
      groupName
    });
  }
}

/**
 * Every name a component object declares in the option groups (`props`, `data`, `computed`, ...)
 * @yields {object} each declared name with its node
 */
export function* iterateProperties({ node, groups }) {
  for (const item of node.properties) {
    const name = item.type === "Property" ? getStaticPropertyName(item) : null;
    const isGroup = Boolean(name) && groups.has(name);
    if (isGroup) {
      yield* iteratePropertyValue({
        value: item.value,
        groupName: name
      });
    }
  }
}

function computedGetterBody(propertyValue) {
  if (propertyValue.type === "FunctionExpression") {
    return propertyValue.body;
  }

  if (propertyValue.type !== "ObjectExpression") {
    return null;
  }

  const getter = findProperty({
    node: propertyValue,
    name: "get",
    isMatching: property => property.value.type === "FunctionExpression"
  });
  return getter ? getter.value.body : null;
}

/** Every computed property of a component object, with its getter body */
export function getComputedProperties(componentObject) {
  const computedNode = findProperty({
    node: componentObject,
    name: "computed",
    isMatching: property => property.value.type === "ObjectExpression"
  });
  if (computedNode?.value.type !== "ObjectExpression") {
    return [];
  }

  return computedNode.value.properties.filter(isProperty).map(property => ({
    key: getStaticPropertyName(property),
    value: computedGetterBody(skipTSAsExpression(property.value))
  }));
}

function isFunctionNode(node) {
  return node.type === "FunctionExpression" || node.type === "ArrowFunctionExpression";
}

/** The getter function of a `computed()` call, or null */
export function getGetterBodyFromComputedFunction(callExpression) {
  const [argument] = callExpression.arguments;
  if (!argument) {
    return null;
  }

  if (isFunctionNode(argument)) {
    return argument;
  }

  if (argument.type !== "ObjectExpression") {
    return null;
  }

  const getter = findProperty({
    node: argument,
    name: "get",
    isMatching: property => isFunctionNode(property.value)
  });
  return getter ? getter.value : null;
}

/**
 * Every handler of a `watch` option entry
 * @yields {object} each handler node
 */
export function* iterateWatchHandlerValues(property) {
  const value = property.type === "Property" ? property.value : property;
  if (value.type === "ObjectExpression") {
    const handler = findProperty({
      node: value,
      name: "handler"
    });
    if (handler) {
      yield handler.value;
    }

    return;
  }

  if (value.type !== "ArrayExpression") {
    yield value;
    return;
  }

  for (const element of value.elements) {
    const isHandler = isDef(element) && element.type !== "SpreadElement";
    if (isHandler) {
      yield* iterateWatchHandlerValues(element);
    }
  }
}

/** The root of a member chain followed by each member access, outermost last */
export function getMemberChaining(node) {
  const nodes = [];
  let current = skipChainExpression(node);
  while (current.type === "MemberExpression") {
    nodes.push(current);
    current = skipChainExpression(current.object);
  }

  return [current, ...nodes.reverse()];
}

function isObjectAssignCall({ callExpression, targetNode }) {
  const { callee, arguments: callArguments } = callExpression;
  return (
    callArguments.length > 0 &&
    callArguments[0] === targetNode &&
    callee?.type === "MemberExpression" &&
    callee.object?.type === "Identifier" &&
    callee.object.name === "Object" &&
    callee.property?.type === "Identifier" &&
    callee.property.name === "assign"
  );
}

function callMutation({ node, target, pathNodes }) {
  const member = pathNodes.at(-1);
  const isMemberCall = Boolean(member) && target.callee === node;
  const callName = isMemberCall ? getStaticPropertyName(member) : null;
  const isMutatingMethod = Boolean(callName) && MUTATING_METHOD.test(callName);
  if (isMutatingMethod) {
    pathNodes.pop();
  }

  const isMutation =
    isMutatingMethod ||
    isObjectAssignCall({
      callExpression: target,
      targetNode: node
    });
  return isMutation
    ? {
        kind: "call",
        node: target,
        pathNodes
      }
    : null;
}

function mutation({ kind, target, pathNodes }) {
  return {
    kind,
    node: target,
    pathNodes
  };
}

/** How the value at `props` is mutated through its parents (assignment, update or mutating call), or null */
export function findMutating(props) {
  const pathNodes = [];
  let node = props;
  let target = node.parent;
  for (;;) {
    switch (target.type) {
      case "AssignmentExpression": {
        return target.left === node
          ? mutation({
              kind: "assignment",
              target,
              pathNodes
            })
          : null;
      }

      case "UpdateExpression": {
        return mutation({
          kind: "update",
          target,
          pathNodes
        });
      }

      case "UnaryExpression": {
        return target.operator === "delete"
          ? mutation({
              kind: "update",
              target,
              pathNodes
            })
          : null;
      }

      case "CallExpression": {
        return callMutation({
          node,
          target,
          pathNodes
        });
      }

      case "MemberExpression": {
        if (target.object !== node) {
          return null;
        }

        pathNodes.push(target);
        break;
      }

      case "ChainExpression": {
        break;
      }

      default: {
        return null;
      }
    }

    node = target;
    target = target.parent;
  }
}
