const IMPORT_BINDING = "ImportBinding";
const TYPE_KIND = "type";

function containsAncestorOfType({ node, type }) {
  for (let current = node; current; current = current.parent) {
    if (current.type === type) {
      return true;
    }

    const isTransparent = current.type === "Identifier" || current.type === "TSQualifiedName";
    if (!isTransparent) {
      return false;
    }
  }

  return false;
}

/** typescript-eslint's `isTypeOnlyReference`: the reference sits in a `typeof` query or a type predicate */
export function isTypeOnlyReference({ variable, reference }) {
  const { identifier } = reference;
  const isTypeQueryOrPredicate =
    containsAncestorOfType({
      node: identifier,
      type: "TSTypeQuery"
    }) ||
    containsAncestorOfType({
      node: identifier,
      type: "TSTypePredicate"
    });
  if (isTypeQueryOrPredicate) {
    return true;
  }

  const isVariableDefinition = variable.defs.some(definition => definition.type === "Variable");
  return isVariableDefinition && reference.isValueReference === false;
}

function isTypeImport(definition) {
  const isImport = definition?.type === IMPORT_BINDING;
  if (!isImport) {
    return false;
  }

  const isSpecifierTypeImport = definition.node.type === "ImportSpecifier" && definition.node.importKind === TYPE_KIND;
  return definition.parent.importKind === TYPE_KIND || isSpecifierTypeImport;
}

function isUsedImport(variable) {
  const isImportedAsType = variable.defs.every(isTypeImport);
  return variable.references.some(reference => {
    const isTypeOnly =
      !isImportedAsType &&
      isTypeOnlyReference({
        variable,
        reference
      });
    return reference.isRead() && !isTypeOnly;
  });
}

function collectImportVariables({ scope, found }) {
  if (!scope.functionExpressionScope) {
    for (const variable of scope.variables) {
      const isImport = variable.defs.length > 0 && variable.defs[0].type === IMPORT_BINDING;
      if (isImport) {
        found.push(variable);
      }
    }
  }

  for (const childScope of scope.childScopes) {
    collectImportVariables({
      scope: childScope,
      found
    });
  }
}

/** typescript-eslint `no-unused-vars`, narrowed to import bindings: the imports that are never read */
export function collectUnusedImports(scopeManager) {
  const found = [];
  collectImportVariables({
    scope: scopeManager.globalScope,
    found
  });
  const unused = [];
  for (const variable of found) {
    const isUsed = variable.eslintUsed || isUsedImport(variable);
    if (!isUsed) {
      unused.push(variable);
    }
  }

  return unused;
}
