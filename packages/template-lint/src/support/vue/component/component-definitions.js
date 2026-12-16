import {
  findProperty,
  findVariable,
  getStaticPropertyName,
  getStringLiteralValue,
  isDef,
  isProperty,
  skipTSAsExpression
} from "#template-lint/src/support/vue/ast/ast.js";

const UNKNOWN_TYPE = ["null"];
const BUILT_IN_OBJECT_TYPES = new Set(["Array", "Function", "Object", "Set", "Map", "WeakSet", "WeakMap", "Date"]);
const OBJECT_UTILITY_TYPES = new Set(["Record", "Partial", "Readonly", "Pick", "Omit", "Required", "InstanceType"]);
const STRING_UTILITY_TYPES = new Set(["Uppercase", "Lowercase", "Capitalize", "Uncapitalize"]);
const ARRAY_UTILITY_TYPES = new Set(["Parameters", "ConstructorParameters"]);
const READONLY_PREFIX = "Readonly";

function typeArgumentsOf(node) {
  return "typeArguments" in node ? node.typeArguments : node.typeParameters;
}

function unknownEntry({ nameKey, node }) {
  return {
    type: "unknown",
    [nameKey]: null,
    node
  };
}

/** The `withDefaults(defineProps(), ...)` call around a `defineProps()` call, or null */
export function getWithDefaults(node) {
  const { parent } = node;
  const hasWithDefaults =
    parent?.type === "CallExpression" &&
    parent.arguments[0] === node &&
    parent.callee.type === "Identifier" &&
    parent.callee.name === "withDefaults";
  return hasWithDefaults ? parent : null;
}

/** An object or array literal, following a single `const` binding */
export function getObjectOrArray({ context, node }) {
  if (node.type === "ObjectExpression" || node.type === "ArrayExpression") {
    return node;
  }

  if (node.type !== "Identifier") {
    return null;
  }

  const variable = findVariable({
    context,
    node
  });
  if (!variable || variable.defs.length !== 1) {
    return null;
  }

  const [definition] = variable.defs;
  const isConstInit =
    definition.type === "Variable" &&
    definition.parent.kind === "const" &&
    definition.node.id.type === "Identifier" &&
    definition.node.init;
  return isConstInit
    ? getObjectOrArray({
        context,
        node: definition.node.init
      })
    : null;
}

function getComponentPropsFromDefine(propsNode) {
  if (propsNode.type === "ObjectExpression") {
    return propsNode.properties.map(property => {
      if (!isProperty(property)) {
        return unknownEntry({
          nameKey: "propName",
          node: property
        });
      }

      const propName = getStaticPropertyName(property);
      return {
        type: "object",
        key: propName === null ? null : property.key,
        propName,
        value: skipTSAsExpression(property.value),
        node: property
      };
    });
  }

  return propsNode.elements.filter(isDef).map(property => {
    const isLiteral = property.type === "Literal" || property.type === "TemplateLiteral";
    const propName = isLiteral ? getStringLiteralValue({ node: property }) : null;
    return {
      type: "array",
      key: propName === null ? null : property,
      propName,
      value: null,
      node: property
    };
  });
}

function getComponentEmitsFromDefine(emitsNode) {
  if (emitsNode.type === "ObjectExpression") {
    return emitsNode.properties.map(property => {
      if (!isProperty(property)) {
        return unknownEntry({
          nameKey: "emitName",
          node: property
        });
      }

      const emitName = getStaticPropertyName(property);
      return {
        type: "object",
        key: emitName === null ? null : property.key,
        emitName,
        value: skipTSAsExpression(property.value),
        node: property
      };
    });
  }

  return emitsNode.elements.filter(isDef).map(emit => {
    const isLiteral = emit.type === "Literal" || emit.type === "TemplateLiteral";
    const emitName = isLiteral ? getStringLiteralValue({ node: emit }) : null;
    return {
      type: "array",
      key: emitName === null ? null : emit,
      emitName,
      value: null,
      node: emit
    };
  });
}

/** Every prop declared in a component's `props` option */
export function getComponentPropsFromOptions(componentObject) {
  const propsNode = findProperty({
    node: componentObject,
    name: "props"
  });
  if (!propsNode) {
    return [];
  }

  const isDeclaration = propsNode.value.type === "ObjectExpression" || propsNode.value.type === "ArrayExpression";
  if (!isDeclaration) {
    return [
      unknownEntry({
        nameKey: "propName",
        node: propsNode.value
      })
    ];
  }

  return getComponentPropsFromDefine(propsNode.value);
}

/** Every emit declared in a component's `emits` option */
export function getComponentEmitsFromOptions(componentObject) {
  const emitsNode = findProperty({
    node: componentObject,
    name: "emits"
  });
  if (!emitsNode) {
    return [];
  }

  const isDeclaration = emitsNode.value.type === "ObjectExpression" || emitsNode.value.type === "ArrayExpression";
  if (!isDeclaration) {
    return [
      unknownEntry({
        nameKey: "emitName",
        node: emitsNode.value
      })
    ];
  }

  return getComponentEmitsFromDefine(emitsNode.value);
}

function* flattenImplementation({ context, node, traversed }) {
  if (node.type === "TSUnionType" || node.type === "TSIntersectionType") {
    for (const typeNode of node.types) {
      yield* flattenImplementation({
        context,
        node: typeNode,
        traversed
      });
    }

    return;
  }

  const isNamedReference = node.type === "TSTypeReference" && node.typeName.type === "Identifier";
  const variable = isNamedReference
    ? findVariable({
        context,
        node,
        name: node.typeName.name
      })
    : null;
  const definitionNode = variable?.defs.length === 1 ? variable.defs[0].node : null;
  if (definitionNode?.type === "TSInterfaceDeclaration") {
    yield definitionNode.body;
    return;
  }

  if (definitionNode?.type !== "TSTypeAliasDeclaration") {
    yield node;
    return;
  }

  const { typeAnnotation } = definitionNode;
  let traversedData = traversed.get(typeAnnotation);
  if (traversedData) {
    yield* traversedData.nodes;

    if (!traversedData.isFinished) {
      yield typeAnnotation;
    }

    return;
  }

  traversedData = {
    nodes: new Set(),
    isFinished: false
  };
  traversed.set(typeAnnotation, traversedData);
  for (const flattened of flattenImplementation({
    context,
    node: typeAnnotation,
    traversed
  })) {
    traversedData.nodes.add(flattened);
  }

  traversedData.isFinished = true;
  yield* traversedData.nodes;
}

function flattenTypeNodes({ context, node }) {
  return [
    ...flattenImplementation({
      context,
      node,
      traversed: new Map()
    })
  ];
}

function inferTypeLiteralType(node) {
  const types = new Set();
  for (const member of node.members) {
    const isCallable =
      member.type === "TSCallSignatureDeclaration" || member.type === "TSConstructSignatureDeclaration";
    types.add(isCallable ? "Function" : "Object");
  }

  return types.size > 0 ? [...types] : ["Object"];
}

function inferLiteralValueType(value) {
  switch (typeof value) {
    case "string": {
      return "String";
    }

    case "number":
    case "bigint": {
      return "Number";
    }

    case "boolean": {
      return "Boolean";
    }

    default: {
      return null;
    }
  }
}

function inferEnumType(node) {
  const types = new Set();
  for (const member of node.members) {
    if (!member.initializer) {
      continue;
    }

    const type = member.initializer.type === "Literal" ? inferLiteralValueType(member.initializer.value) : "null";
    if (type) {
      types.add(type);
    }
  }

  return types.size > 0 ? [...types] : ["Number"];
}

function inferUtilityType({ context, node, checked }) {
  const { name } = node.typeName;
  const candidates = name.startsWith(READONLY_PREFIX) ? [name, name.slice(READONLY_PREFIX.length)] : [name];
  const builtIn = candidates.find(candidate => BUILT_IN_OBJECT_TYPES.has(candidate));
  if (builtIn) {
    return [builtIn];
  }

  if (OBJECT_UTILITY_TYPES.has(name)) {
    return ["Object"];
  }

  if (STRING_UTILITY_TYPES.has(name)) {
    return ["String"];
  }

  if (ARRAY_UTILITY_TYPES.has(name)) {
    return ["Array"];
  }

  const params = typeArgumentsOf(node)?.params ?? [];
  function inferParam(index) {
    return inferRuntimeType({
      context,
      node: params[index],
      checked
    });
  }

  if (name === "NonNullable" && params[0]) {
    return inferParam(0).filter(type => type !== "null");
  }

  if (name === "Extract" && params[1]) {
    return inferParam(1);
  }

  const isPassThrough = (name === "Exclude" || name === "OmitThisParameter") && params[0];
  return isPassThrough ? inferParam(0) : UNKNOWN_TYPE;
}

function inferTypeReference({ context, node, checked }) {
  if (node.typeName.type !== "Identifier") {
    return UNKNOWN_TYPE;
  }

  const variable = findVariable({
    context,
    node,
    name: node.typeName.name
  });
  const definitionNode = variable?.defs.length === 1 ? variable.defs[0].node : null;
  if (definitionNode?.type === "TSInterfaceDeclaration") {
    return ["Object"];
  }

  const isUncheckedAlias =
    definitionNode?.type === "TSTypeAliasDeclaration" && !checked.has(definitionNode.typeAnnotation);
  if (isUncheckedAlias) {
    checked.add(definitionNode.typeAnnotation);
    return inferRuntimeType({
      context,
      node: definitionNode.typeAnnotation,
      checked
    });
  }

  if (definitionNode?.type === "TSEnumDeclaration") {
    return inferEnumType(definitionNode);
  }

  return inferUtilityType({
    context,
    node,
    checked
  });
}

function inferLiteralType(node) {
  if (node.literal.type !== "Literal") {
    return UNKNOWN_TYPE;
  }

  return [inferLiteralValueType(node.literal.value) ?? UNKNOWN_TYPE[0]];
}

/** The runtime types a TypeScript type node stands for; without type information an unknown type is `null` */
export function inferRuntimeType({ context, node, checked = new Set() }) {
  switch (node.type) {
    case "TSStringKeyword":
    case "TSTemplateLiteralType": {
      return ["String"];
    }

    case "TSNumberKeyword": {
      return ["Number"];
    }

    case "TSBooleanKeyword": {
      return ["Boolean"];
    }

    case "TSObjectKeyword": {
      return ["Object"];
    }

    case "TSTypeLiteral": {
      return inferTypeLiteralType(node);
    }

    case "TSFunctionType": {
      return ["Function"];
    }

    case "TSArrayType":
    case "TSTupleType": {
      return ["Array"];
    }

    case "TSSymbolKeyword": {
      return ["Symbol"];
    }

    case "TSLiteralType": {
      return inferLiteralType(node);
    }

    case "TSTypeReference": {
      return inferTypeReference({
        context,
        node,
        checked
      });
    }

    case "TSUnionType":
    case "TSIntersectionType": {
      const types = new Set();
      for (const typeNode of node.types) {
        for (const type of inferRuntimeType({
          context,
          node: typeNode,
          checked
        })) {
          types.add(type);
        }
      }

      return [...types];
    }

    default: {
      return UNKNOWN_TYPE;
    }
  }
}

function memberKeyName(key) {
  return key.type === "Identifier" ? key.name : String(key.value);
}

function isNamedMemberKey(key) {
  return key.type === "Identifier" || key.type === "Literal";
}

function membersOf(node) {
  return node.type === "TSTypeLiteral" ? node.members : node.body;
}

function* extractRuntimeProps({ context, node }) {
  for (const member of membersOf(node)) {
    if (member.type !== "TSPropertySignature" && member.type !== "TSMethodSignature") {
      continue;
    }

    if (!isNamedMemberKey(member.key)) {
      yield unknownEntry({
        nameKey: "propName",
        node: member.key
      });
      continue;
    }

    let types;
    if (member.type === "TSMethodSignature") {
      types = ["Function"];
    } else if (member.typeAnnotation) {
      types = inferRuntimeType({
        context,
        node: member.typeAnnotation.typeAnnotation
      });
    }

    yield {
      type: "type",
      key: member.key,
      propName: memberKeyName(member.key),
      node: member,
      required: !member.optional,
      types: types || UNKNOWN_TYPE
    };
  }
}

function* extractEventNames({ eventName, member }) {
  const hasTypedName = eventName?.type === "Identifier" && eventName.typeAnnotation?.type === "TSTypeAnnotation";
  if (!hasTypedName) {
    return;
  }

  const typeNode = eventName.typeAnnotation.typeAnnotation;
  const literalTypes = typeNode.type === "TSUnionType" ? typeNode.types : [typeNode];
  for (const literalType of literalTypes) {
    if (literalType.type !== "TSLiteralType" || literalType.literal.type !== "Literal") {
      continue;
    }

    yield {
      type: "type",
      key: literalType,
      emitName: String(literalType.literal.value),
      node: member
    };
  }
}

function* extractRuntimeEmits(node) {
  if (node.type === "TSFunctionType") {
    yield* extractEventNames({
      eventName: node.params[0],
      member: node
    });
    return;
  }

  for (const member of membersOf(node)) {
    if (member.type === "TSCallSignatureDeclaration") {
      yield* extractEventNames({
        eventName: member.params[0],
        member
      });
      continue;
    }

    if (member.type !== "TSPropertySignature" && member.type !== "TSMethodSignature") {
      continue;
    }

    yield isNamedMemberKey(member.key)
      ? {
          type: "type",
          key: member.key,
          emitName: memberKeyName(member.key),
          node: member
        }
      : unknownEntry({
          nameKey: "emitName",
          node: member.key
        });
  }
}

function* extractRuntimeSlots(node) {
  for (const member of membersOf(node)) {
    if (member.type !== "TSPropertySignature" && member.type !== "TSMethodSignature") {
      continue;
    }

    yield isNamedMemberKey(member.key)
      ? {
          type: "type",
          key: member.key,
          slotName: memberKeyName(member.key),
          node: member
        }
      : unknownEntry({
          nameKey: "slotName",
          node: member.key
        });
  }
}

function isTypeLiteralLike(node) {
  return node.type === "TSInterfaceBody" || node.type === "TSTypeLiteral";
}

function fromTypeDefine({ context, typeNode, nameKey, isLiteralLike, extract }) {
  const result = [];
  for (const definitionNode of flattenTypeNodes({
    context,
    node: typeNode
  })) {
    if (isLiteralLike(definitionNode)) {
      result.push(...extract(definitionNode));
      continue;
    }

    result.push(
      unknownEntry({
        nameKey,
        node: definitionNode
      })
    );
  }

  return result;
}

function fromMacroCall({ context, node, nameKey, fromDefine, fromType }) {
  if (node.arguments.length > 0) {
    const definitionNode = getObjectOrArray({
      context,
      node: node.arguments[0]
    });
    return definitionNode
      ? fromDefine(definitionNode)
      : [
          unknownEntry({
            nameKey,
            node: node.arguments[0]
          })
        ];
  }

  const typeArguments = typeArgumentsOf(node);
  if (typeArguments && typeArguments.params.length > 0) {
    return fromType(typeArguments.params[0]);
  }

  return [
    unknownEntry({
      nameKey,
      node: null
    })
  ];
}

/** Every prop a `defineProps()` call declares */
export function getComponentPropsFromDefineProps({ context, node }) {
  return fromMacroCall({
    context,
    node,
    nameKey: "propName",
    fromDefine: getComponentPropsFromDefine,
    fromType: typeNode =>
      fromTypeDefine({
        context,
        typeNode,
        nameKey: "propName",
        isLiteralLike: isTypeLiteralLike,
        extract: definitionNode =>
          extractRuntimeProps({
            context,
            node: definitionNode
          })
      })
  });
}

/** Every event a `defineEmits()` call declares */
export function getComponentEmitsFromDefineEmits({ context, node }) {
  return fromMacroCall({
    context,
    node,
    nameKey: "emitName",
    fromDefine: getComponentEmitsFromDefine,
    fromType: typeNode =>
      fromTypeDefine({
        context,
        typeNode,
        nameKey: "emitName",
        isLiteralLike: definitionNode => isTypeLiteralLike(definitionNode) || definitionNode.type === "TSFunctionType",
        extract: extractRuntimeEmits
      })
  });
}

/** Every slot a `defineSlots()` call declares */
export function getComponentSlotsFromDefineSlots({ context, node }) {
  const typeArguments = typeArgumentsOf(node);
  if (typeArguments && typeArguments.params.length > 0) {
    return fromTypeDefine({
      context,
      typeNode: typeArguments.params[0],
      nameKey: "slotName",
      isLiteralLike: isTypeLiteralLike,
      extract: extractRuntimeSlots
    });
  }

  return [
    unknownEntry({
      nameKey: "slotName",
      node: null
    })
  ];
}

function nonSpread(node) {
  return node?.type === "SpreadElement" ? null : node;
}

/** The model name, options and type a `defineModel()` call declares */
export function getComponentModelFromDefineModel({ node }) {
  let name = {
    modelName: "modelValue",
    node: null
  };
  let options = nonSpread(node.arguments[0]);
  if (node.arguments.length > 0) {
    const nameNodeCandidate = skipTSAsExpression(node.arguments[0]);
    if (nameNodeCandidate.type === "Literal") {
      name = {
        modelName: String(nameNodeCandidate.value),
        node: nameNodeCandidate
      };
      options = nonSpread(node.arguments[1]);
    }
  }

  const typeArguments = typeArgumentsOf(node);
  return {
    name,
    options,
    typeNode: typeArguments && typeArguments.params.length > 0 ? typeArguments.params[0] : null
  };
}

/** Whether a `defineProps()` call is wrapped in `withDefaults()` */
export function hasWithDefaults(node) {
  return getWithDefaults(node) !== null;
}

/** `left` of an AssignmentPattern (a defaulted parameter), else the node */
export function skipDefaultParamValue(node) {
  let current = node;
  while (current?.type === "AssignmentPattern") {
    current = current.left;
  }

  return current;
}

/** Whether a node sits inside `export default` */
export function isInExportDefault(node) {
  for (let parent = node.parent; parent; parent = parent.parent) {
    if (parent.type === "ExportDefaultDeclaration") {
      return true;
    }
  }

  return false;
}
