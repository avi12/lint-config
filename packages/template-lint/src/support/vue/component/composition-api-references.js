import { findVariable, ReferenceTracker } from "@eslint-community/eslint-utils";

const REF_FACTORIES = ["ref", "computed", "toRef", "customRef", "shallowRef", "useTemplateRef", "toRefs"];
const referencesCache = new WeakMap();

/** Wraps a trace map under every package the composition API is imported from */
function createCompositionApiTraceMap(map) {
  return {
    vue: map,
    "@vue/composition-api": map,
    "@nuxtjs/composition-api": map,
    "#imports": map
  };
}

/**
 * Every reference `map` tracks, imported from Vue (or a composition API package) or global
 * @yields {object} each tracked reference, as ReferenceTracker reports it
 */
export function* iterateReferencesTraceMap({ tracker, map }) {
  const esmTraceMap = createCompositionApiTraceMap({
    ...map,
    [ReferenceTracker.ESM]: true
  });
  yield* tracker.iterateEsmReferences(esmTraceMap);
  yield* tracker.iterateGlobalReferences(map);
}

/**
 * Every call to one of `names` (imported from Vue, or global) in the file
 * @yields {{ node: object, name: string }} each call and the name it calls
 */
export function* iterateVueCalls({ context, names }) {
  const { scopeManager } = context.sourceCode;
  const tracker = new ReferenceTracker(scopeManager.globalScope ?? scopeManager.scopes[0]);
  const map = {};
  for (const name of names) {
    map[name] = { [ReferenceTracker.CALL]: true };
  }

  const references = iterateReferencesTraceMap({
    tracker,
    map
  });
  for (const { node, path } of references) {
    yield {
      node,
      name: path.at(-1)
    };
  }
}

function globalScopeOf(context) {
  const { scopeManager } = context.sourceCode;
  return scopeManager.globalScope ?? scopeManager.scopes[0];
}

function* iterateDefineModels(globalScope) {
  const variable = globalScope.set.get("defineModel");
  const references = variable?.defs.length === 0 ? [...variable.references] : [];
  for (const reference of globalScope.through) {
    if (reference.identifier.name === "defineModel") {
      references.push(reference);
    }
  }

  for (const { identifier } of references) {
    if (identifier.parent.type === "CallExpression" && identifier.parent.callee === identifier) {
      yield identifier.parent;
    }
  }
}

function assignedPatternOf(node) {
  const { parent } = node;
  if (parent.type === "VariableDeclarator") {
    return parent.id;
  }

  return parent.type === "AssignmentExpression" && parent.operator === "=" ? parent.left : null;
}

/** What every ref created by `ref()`, `computed()`, `toRefs()`, `defineModel()` and friends is referenced as */
function createExtractor(context) {
  const processedIds = new Set();
  const references = new Map();
  const globalScope = globalScopeOf(context);

  function processExpression({ node, refContext }) {
    const { parent } = node;
    const isAssigned = parent.type === "AssignmentExpression" && parent.operator === "=" && parent.right === node;
    const isDeclared = parent.type === "VariableDeclarator" && parent.init === node;
    if (!isAssigned && !isDeclared) {
      return false;
    }

    processPattern({
      node: isAssigned ? parent.left : parent.id,
      refContext: {
        ...refContext,
        defineChain: [node, ...refContext.defineChain]
      }
    });
    return true;
  }

  function processMemberExpression({ node, refContext }) {
    const isProcessed = processExpression({
      node,
      refContext
    });
    if (!isProcessed) {
      references.set(node, {
        type: "expression",
        node,
        ...refContext
      });
    }
  }

  function processIdentifierPattern({ node, refContext }) {
    if (processedIds.has(node)) {
      return;
    }

    processedIds.add(node);
    const variable = findVariable(globalScope, node);
    for (const reference of variable?.references ?? []) {
      const resolvedDefinitions = reference.resolved?.defs ?? [];
      const definition =
        resolvedDefinitions.length === 1 && resolvedDefinitions[0].type === "Variable" ? resolvedDefinitions[0] : null;
      const isDeclaration = definition?.name === reference.identifier;
      const isHandled =
        isDeclaration ||
        (reference.isRead() &&
          processExpression({
            node: reference.identifier,
            refContext
          }));
      if (isHandled) {
        continue;
      }

      references.set(reference.identifier, {
        type: reference.isWrite() ? "pattern" : "expression",
        node: reference.identifier,
        variableDeclarator: definition ? definition.node : null,
        variableDeclaration: definition ? definition.parent : null,
        ...refContext
      });
    }
  }

  function processPattern({ node, refContext }) {
    if (node.type === "Identifier") {
      processIdentifierPattern({
        node,
        refContext
      });
    } else if (node.type === "ObjectPattern") {
      references.set(node, {
        type: "pattern",
        node,
        ...refContext
      });
    } else if (node.type === "AssignmentPattern") {
      processPattern({
        node: node.left,
        refContext
      });
    }
  }

  function processToRefs({ pattern, refContext }) {
    if (pattern.type === "ObjectPattern") {
      for (const property of pattern.properties) {
        if (property.type === "Property") {
          processPattern({
            node: property.value,
            refContext
          });
        }
      }

      return;
    }

    if (pattern.type !== "Identifier") {
      return;
    }

    const variable = findVariable(globalScope, pattern);
    for (const reference of variable?.references ?? []) {
      const { parent } = reference.identifier;
      const isPropertyRead =
        reference.isRead() && parent.type === "MemberExpression" && parent.object === reference.identifier;
      if (isPropertyRead) {
        processMemberExpression({
          node: parent,
          refContext
        });
      }
    }
  }

  function processDefineRef({ node, method }) {
    const pattern = assignedPatternOf(node);
    const refContext = {
      method,
      define: node,
      defineChain: [node]
    };
    if (!pattern) {
      if (method !== "toRefs") {
        references.set(node, {
          type: "expression",
          node,
          ...refContext
        });
      }

      return;
    }

    if (method === "toRefs") {
      processToRefs({
        pattern,
        refContext
      });
      return;
    }

    processPattern({
      node: pattern,
      refContext
    });
  }

  function processDefineModel(node) {
    let pattern = assignedPatternOf(node);
    if (!pattern) {
      return;
    }

    if (pattern.type === "ArrayPattern" && pattern.elements[0]) {
      [pattern] = pattern.elements;
    }

    processPattern({
      node: pattern,
      refContext: {
        method: "defineModel",
        define: node,
        defineChain: [node]
      }
    });
  }

  for (const { node, name } of iterateVueCalls({
    context,
    names: REF_FACTORIES
  })) {
    processDefineRef({
      node,
      method: name
    });
  }

  for (const node of iterateDefineModels(globalScope)) {
    processDefineModel(node);
  }

  return {
    get(node) {
      return references.get(node) ?? null;
    }
  };
}

/** The refs of a file, by the node they are referenced through; cached per file */
export function extractRefObjectReferences(context) {
  const { ast } = context.sourceCode;
  let references = referencesCache.get(ast);
  if (!references) {
    references = createExtractor(context);
    referencesCache.set(ast, references);
  }

  return references;
}
