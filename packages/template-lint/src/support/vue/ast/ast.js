import * as eslintUtils from "@eslint-community/eslint-utils";

/** Whether a value is neither null nor undefined */
export function isDef(value) {
  return value !== null && value !== undefined;
}

/** Whether a node is a `Property` of an object literal */
export function isProperty(node) {
  return node.type === "Property" && (!node.parent || node.parent.type === "ObjectExpression");
}

/** Whether a node is a template element */
export function isVElement(node) {
  return node.type === "VElement";
}

/** Whether a node is a string literal or a template literal without expressions */
export function isStringLiteral(node) {
  return (
    (node.type === "Literal" && typeof node.value === "string") ||
    (node.type === "TemplateLiteral" && node.expressions.length === 0)
  );
}

/** The string value of a literal node, or null */
export function getStringLiteralValue({ node, shouldOnlyAcceptStrings = false }) {
  if (node.type === "Literal") {
    if (node.value === null || node.value === undefined) {
      return shouldOnlyAcceptStrings || node.bigint === null || node.bigint === undefined ? null : node.bigint;
    }

    if (typeof node.value === "string") {
      return node.value;
    }

    return shouldOnlyAcceptStrings ? null : String(node.value);
  }

  const isPlainTemplate = node.type === "TemplateLiteral" && node.expressions.length === 0 && node.quasis.length === 1;
  return isPlainTemplate ? node.quasis[0].value.cooked : null;
}

/** The static name of a property, method or member access, or null */
export function getStaticPropertyName(node) {
  if (node.type === "Property" || node.type === "MethodDefinition") {
    const { key } = node;
    if (!node.computed && key.type === "Identifier") {
      return key.name;
    }

    return getStringLiteralValue({ node: key });
  }

  if (node.type !== "MemberExpression") {
    return null;
  }

  const { property } = node;
  if (!node.computed) {
    return property.type === "Identifier" ? property.name : null;
  }

  return getStringLiteralValue({ node: property });
}

/** The property named `name` of an object literal, or null */
export function findProperty({ node, name, isMatching }) {
  return (
    node.properties.find(
      property => isProperty(property) && getStaticPropertyName(property) === name && (isMatching?.(property) ?? true)
    ) ?? null
  );
}

/** Unwraps `x as T` */
export function skipTSAsExpression(node) {
  if (!node) {
    return node;
  }

  return node.type === "TSAsExpression" ? skipTSAsExpression(node.expression) : node;
}

/** Unwraps a `ChainExpression` */
export function skipChainExpression(node) {
  if (!node) {
    return node;
  }

  return node.type === "ChainExpression" ? skipChainExpression(node.expression) : node;
}

/** The parent of a node, skipping `x as T` wrappers */
export function getParent(node) {
  let { parent } = node;
  while (parent.type === "TSAsExpression") {
    parent = parent.parent;
  }

  return parent;
}

/** Whether `target` lies inside a range or node */
export function isInRange({ rangeOrNode, target }) {
  const range = Array.isArray(rangeOrNode) ? rangeOrNode : rangeOrNode.range;
  return range[0] <= target.range[0] && target.range[1] <= range[1];
}

/** Whether the template body ended at an unexpected end of file */
export function hasInvalidEOF(node) {
  const body = node.templateBody;
  return Boolean(body?.errors?.some(error => typeof error.code === "string" && error.code.startsWith("eof-")));
}

/** The innermost scope holding `currentNode`, skipping function-expression-name scopes */
export function getScope({ context, currentNode }) {
  const isInner = currentNode.type !== "Program";
  const { scopeManager } = context.sourceCode;
  for (let node = currentNode; node; node = node.parent) {
    const scope = scopeManager.acquire(node, isInner);
    if (scope) {
      return scope.type === "function-expression-name" ? scope.childScopes[0] : scope;
    }
  }

  return scopeManager.scopes[0];
}

/** The variable an identifier (or name) refers to from `node`'s scope */
export function findVariable({ context, node, name = node }) {
  return eslintUtils.findVariable(
    getScope({
      context,
      currentNode: node
    }),
    name
  );
}

/** Whether a node is `this`, or a `const` holding `this` */
export function isThis({ node, context }) {
  if (node.type === "ThisExpression") {
    return true;
  }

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

  const variable = findVariable({
    context,
    node
  });
  if (variable === null || variable.defs.length !== 1) {
    return false;
  }

  const [definition] = variable.defs;
  const isConstAlias =
    definition.type === "Variable" && definition.parent.kind === "const" && definition.node.id.type === "Identifier";
  return isConstAlias && definition.node.init?.type === "ThisExpression";
}

/** The plain attribute `name` of an element (with `value`, when given), or null */
export function getAttribute({ node, name, value }) {
  return (
    node.startTag.attributes.find(
      attribute =>
        !attribute.directive &&
        attribute.key.name === name &&
        (value === undefined || (attribute.value !== null && attribute.value.value === value))
    ) ?? null
  );
}

/** The directive `v-<name>` of an element (with `argument`, when given), or null */
export function getDirective({ node, name, argument }) {
  return (
    node.startTag.attributes.find(
      attribute =>
        attribute.directive &&
        attribute.key.name.name === name &&
        (argument === undefined ||
          (attribute.key.argument?.type === "VIdentifier" && attribute.key.argument.name) === argument)
    ) ?? null
  );
}

/** Whether an element has the plain attribute `name` */
export function hasAttribute({ node, name, value }) {
  return Boolean(
    getAttribute({
      node,
      name,
      value
    })
  );
}

/** Whether an element has the directive `v-<name>` */
export function hasDirective({ node, name, argument }) {
  return Boolean(
    getDirective({
      node,
      name,
      argument
    })
  );
}

const TYPE_NODE_TYPES = new Set([
  "TSAbstractKeyword",
  "TSAnyKeyword",
  "TSAsyncKeyword",
  "TSArrayType",
  "TSBigIntKeyword",
  "TSBooleanKeyword",
  "TSConditionalType",
  "TSConstructorType",
  "TSDeclareKeyword",
  "TSExportKeyword",
  "TSFunctionType",
  "TSImportType",
  "TSIndexedAccessType",
  "TSInferType",
  "TSIntersectionType",
  "TSIntrinsicKeyword",
  "TSLiteralType",
  "TSMappedType",
  "TSNamedTupleMember",
  "TSNeverKeyword",
  "TSNullKeyword",
  "TSNumberKeyword",
  "TSObjectKeyword",
  "TSOptionalType",
  "TSQualifiedName",
  "TSPrivateKeyword",
  "TSProtectedKeyword",
  "TSPublicKeyword",
  "TSReadonlyKeyword",
  "TSRestType",
  "TSStaticKeyword",
  "TSStringKeyword",
  "TSSymbolKeyword",
  "TSTemplateLiteralType",
  "TSThisType",
  "TSTupleType",
  "TSTypeLiteral",
  "TSTypeOperator",
  "TSTypePredicate",
  "TSTypeQuery",
  "TSTypeReference",
  "TSUndefinedKeyword",
  "TSUnionType",
  "TSUnknownKeyword",
  "TSVoidKeyword"
]);

/** Whether a node sits inside a TypeScript type */
export function isWithinTypeNode(node) {
  for (let target = node; target; target = target.parent) {
    if (TYPE_NODE_TYPES.has(target.type)) {
      return true;
    }
  }

  return false;
}
