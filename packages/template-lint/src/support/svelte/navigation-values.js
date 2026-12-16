import { getPropertyName } from "@eslint-community/eslint-utils";

import { createVariableFinder, getScope } from "./ast-utils.js";

const ABSOLUTE_URL = /^[+a-z]*:/iu;
const FRAGMENT = "#";

/** A resolver for one checked value: variable lookups (cycle-safe) and the scope of any node */
export function createResolver(context) {
  return {
    findVariable: createVariableFinder(context),
    scopeFor: node =>
      getScope({
        context,
        node
      })
  };
}

function resolveBindingIdentifier({ resolver, node }) {
  const variable = resolver.findVariable(node);
  return variable?.identifiers.length ? variable.identifiers[0] : null;
}

function resolveVariableInit({ resolver, node }) {
  const binding = resolveBindingIdentifier({
    resolver,
    node
  });
  return binding?.parent.type === "VariableDeclarator" ? binding.parent.init : null;
}

function arrayIndex(key) {
  const index = Number(key);
  return Number.isInteger(index) && index >= 0 && String(index) === key ? index : null;
}

function resolveToLiteralSource({ resolver, node }) {
  if (node.type === "Identifier") {
    return resolveVariableInit({
      resolver,
      node
    });
  }

  if (node.type !== "MemberExpression") {
    return null;
  }

  const key = getPropertyName(node, resolver.scopeFor(node));
  return key === null
    ? null
    : accessKey({
        resolver,
        expression: node.object,
        key
      });
}

function resolveToType({ resolver, node, type }) {
  for (
    let current = node;
    current;
    current = resolveToLiteralSource({
      resolver,
      node: current
    })
  ) {
    if (current.type === type) {
      return current;
    }
  }

  return null;
}

function flattenElements({ resolver, array, index }) {
  const flattened = [];
  for (const element of array.elements) {
    if (flattened.length > index) {
      break;
    }

    if (element?.type !== "SpreadElement") {
      flattened.push(element);
      continue;
    }

    const spread = resolveToType({
      resolver,
      node: element.argument,
      type: "ArrayExpression"
    });
    const nested =
      spread &&
      flattenElements({
        resolver,
        array: spread,
        index: index - flattened.length
      });
    if (!nested) {
      return null;
    }

    flattened.push(...nested);
  }

  return flattened;
}

function resolveElement({ resolver, expression, index }) {
  const array = resolveToType({
    resolver,
    node: expression,
    type: "ArrayExpression"
  });
  const flattened =
    array &&
    flattenElements({
      resolver,
      array,
      index
    });
  return flattened?.[index] ?? null;
}

function lookupProperty({ resolver, expression, key }) {
  const object = resolveToType({
    resolver,
    node: expression,
    type: "ObjectExpression"
  });
  if (object === null) {
    return { type: "unknown" };
  }

  let result = { type: "absent" };
  for (const property of object.properties) {
    if (property.type === "SpreadElement") {
      const spread = lookupProperty({
        resolver,
        expression: property.argument,
        key
      });
      result = spread.type === "absent" ? result : spread;
      continue;
    }

    const name = getPropertyName(property, resolver.scopeFor(property));
    if (name === null) {
      result = { type: "unknown" };
    } else if (name === key) {
      result = {
        type: "found",
        value: property.value
      };
    }
  }

  return result;
}

function resolveProperty({ resolver, expression, key }) {
  const lookup = lookupProperty({
    resolver,
    expression,
    key
  });
  return lookup.type === "found" ? lookup.value : null;
}

function accessKey({ resolver, expression, key }) {
  const index = arrayIndex(key);
  return index === null
    ? resolveProperty({
        resolver,
        expression,
        key
      })
    : resolveElement({
        resolver,
        expression,
        index
      });
}

function eachBlockOf(node) {
  const { parent } = node;
  if (parent === undefined) {
    return null;
  }

  if (parent.type === "SvelteEachBlock") {
    const { context } = parent;
    return context === null || node !== context
      ? null
      : {
          array: parent.expression,
          context
        };
  }

  if (parent.type === "Property" && parent.parent.type === "ObjectPattern") {
    return eachBlockOf(parent.parent);
  }

  return parent.type === "ArrayPattern" ? eachBlockOf(parent) : null;
}

function destructuredObjectValue({ resolver, pattern, element, binding }) {
  for (const property of pattern.properties) {
    if (property.type !== "Property") {
      continue;
    }

    const key = getPropertyName(property, resolver.scopeFor(property));
    const propertyValue =
      key === null
        ? null
        : resolveProperty({
            resolver,
            expression: element,
            key
          });
    const result =
      propertyValue === null
        ? null
        : destructuredValue({
            resolver,
            pattern: property.value,
            element: propertyValue,
            binding
          });
    if (result !== null) {
      return result;
    }
  }

  return null;
}

function destructuredArrayValue({ resolver, pattern, element, binding }) {
  for (const [index, subPattern] of pattern.elements.entries()) {
    const elementValue =
      subPattern === null
        ? null
        : resolveElement({
            resolver,
            expression: element,
            index
          });
    const result =
      elementValue === null
        ? null
        : destructuredValue({
            resolver,
            pattern: subPattern,
            element: elementValue,
            binding
          });
    if (result !== null) {
      return result;
    }
  }

  return null;
}

function destructuredValue({ resolver, pattern, element, binding }) {
  if (pattern === binding) {
    return element;
  }

  if (pattern.type === "ObjectPattern") {
    return destructuredObjectValue({
      resolver,
      pattern,
      element,
      binding
    });
  }

  return pattern.type === "ArrayPattern"
    ? destructuredArrayValue({
        resolver,
        pattern,
        element,
        binding
      })
    : null;
}

function isResolveCall({ resolver, node, resolveReferences }) {
  const { callee } = node;
  const isCall =
    node.type === "CallExpression" &&
    ((callee.type === "Identifier" && resolveReferences.has(callee)) ||
      (callee.type === "MemberExpression" &&
        callee.property.type === "Identifier" &&
        resolveReferences.has(callee.property)));
  if (isCall) {
    return true;
  }

  const init =
    node.type === "Identifier"
      ? resolveVariableInit({
          resolver,
          node
        })
      : null;
  return (
    init !== null &&
    isResolveCall({
      resolver,
      node: init,
      resolveReferences
    })
  );
}

function isEmpty(node) {
  const isEmptyLiteral = node.type === "Literal" && node.value === "";
  const isEmptyTemplate =
    node.type === "TemplateLiteral" &&
    node.expressions.length === 0 &&
    node.quasis.length === 1 &&
    node.quasis[0].value.raw === "";
  return isEmptyLiteral || isEmptyTemplate;
}

function isNullish(node) {
  if (node.type === "Identifier") {
    return node.name === "undefined";
  }

  return node.type === "Literal" && node.value === null;
}

function isAbsoluteUrl(node) {
  switch (node.type) {
    case "BinaryExpression":
      return node.operator === "+" && (isAbsoluteUrl(node.left) || isAbsoluteUrl(node.right));
    case "Literal":
      return typeof node.value === "string" && ABSOLUTE_URL.test(node.value);
    case "SvelteLiteral":
      return ABSOLUTE_URL.test(node.value);
    case "TemplateLiteral":
      return node.expressions.some(isAbsoluteUrl) || node.quasis.some(quasi => ABSOLUTE_URL.test(quasi.value.raw));
    default:
      return false;
  }
}

function startsWith({ resolver, node, prefix }) {
  switch (node.type) {
    case "BinaryExpression":
      return (
        node.operator === "+" &&
        startsWith({
          resolver,
          node: node.left,
          prefix
        })
      );
    case "Identifier": {
      const init = resolveVariableInit({
        resolver,
        node
      });
      return (
        init !== null &&
        startsWith({
          resolver,
          node: init,
          prefix
        })
      );
    }
    case "Literal":
      return typeof node.value === "string" && node.value.startsWith(prefix);
    case "SvelteLiteral":
      return node.value.startsWith(prefix);
    case "TemplateElement":
      return node.value.raw.startsWith(prefix);
    case "TemplateLiteral":
      return (
        (node.expressions.length >= 1 &&
          startsWith({
            resolver,
            node: node.expressions[0],
            prefix
          })) ||
        (node.quasis.length >= 1 &&
          startsWith({
            resolver,
            node: node.quasis[0],
            prefix
          }))
      );
    default:
      return false;
  }
}

function isEachItemAllowed({ check, binding, key }) {
  const { resolver } = check;
  const each = eachBlockOf(binding);
  const array =
    each &&
    resolveToType({
      resolver,
      node: each.array,
      type: "ArrayExpression"
    });
  if (!array) {
    return false;
  }

  for (const element of array.elements) {
    if (element === null || element.type === "SpreadElement") {
      return false;
    }

    let bound = destructuredValue({
      resolver,
      pattern: each.context,
      element,
      binding
    });
    if (bound !== null && key !== undefined) {
      bound = accessKey({
        resolver,
        expression: bound,
        key
      });
    }

    if (
      bound === null ||
      !isValueAllowed({
        ...check,
        value: bound
      })
    ) {
      return false;
    }
  }

  return true;
}

function isMemberAllowed({ check, value }) {
  const { resolver } = check;
  const key = getPropertyName(value, resolver.scopeFor(value));
  if (key === null) {
    return false;
  }

  if (value.object.type !== "Identifier") {
    const target = accessKey({
      resolver,
      expression: value.object,
      key
    });
    return (
      target !== null &&
      isValueAllowed({
        ...check,
        value: target
      })
    );
  }

  const binding = resolveBindingIdentifier({
    resolver,
    node: value.object
  });
  if (binding === null) {
    return false;
  }

  if (
    isEachItemAllowed({
      check,
      binding,
      key
    })
  ) {
    return true;
  }

  const init = binding.parent.type === "VariableDeclarator" ? binding.parent.init : null;
  const target =
    init === null
      ? null
      : accessKey({
          resolver,
          expression: init,
          key
        });
  return (
    target !== null &&
    isValueAllowed({
      ...check,
      value: target
    })
  );
}

/**
 * Whether a navigation target is known safe: a `resolve()` call (directly or through variables, each-block items,
 * object and array literals), or one of the shapes `config` allows (`allowAbsolute`, `allowEmpty`, `allowFragment`,
 * `allowNullish`). `check` is `{ resolver, resolveReferences, config, value }`.
 */
export function isValueAllowed(check) {
  const { resolver, resolveReferences, config, value } = check;
  if (value.type === "Identifier") {
    const binding = resolveBindingIdentifier({
      resolver,
      node: value
    });
    if (binding?.parent.type === "VariableDeclarator") {
      return (
        binding.parent.init !== null &&
        isValueAllowed({
          ...check,
          value: binding.parent.init
        })
      );
    }

    if (
      binding !== null &&
      isEachItemAllowed({
        check,
        binding
      })
    ) {
      return true;
    }
  }

  if (
    value.type === "MemberExpression" &&
    isMemberAllowed({
      check,
      value
    })
  ) {
    return true;
  }

  if (value.type === "ConditionalExpression") {
    return (
      isValueAllowed({
        ...check,
        value: value.consequent
      }) &&
      isValueAllowed({
        ...check,
        value: value.alternate
      })
    );
  }

  return (
    (config.allowAbsolute && isAbsoluteUrl(value)) ||
    (config.allowEmpty && isEmpty(value)) ||
    (config.allowFragment &&
      startsWith({
        resolver,
        node: value,
        prefix: FRAGMENT
      })) ||
    (config.allowNullish && isNullish(value)) ||
    isResolveCall({
      resolver,
      node: value,
      resolveReferences
    })
  );
}
