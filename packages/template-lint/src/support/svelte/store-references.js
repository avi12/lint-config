import { ReferenceTracker } from "@eslint-community/eslint-utils";

import { findVariable } from "./ast-utils.js";

const STORE_CREATORS = ["writable", "readable", "derived"];

/**
 * Every call of a `svelte/store` creator (`writable`, `readable`, `derived`)
 * @yields {{ node: object, name: string }} The call and the creator it calls
 */
export function* extractStoreReferences({ context, storeNames = STORE_CREATORS }) {
  const referenceTracker = new ReferenceTracker(context.sourceCode.scopeManager.globalScope);
  const creators = Object.fromEntries(
    STORE_CREATORS.map(name => [name, { [ReferenceTracker.CALL]: storeNames.includes(name) }])
  );
  for (const { node, path } of referenceTracker.iterateEsmReferences({
    "svelte/store": {
      [ReferenceTracker.ESM]: true,
      ...creators
    }
  })) {
    yield {
      node,
      name: path.at(-1)
    };
  }
}

/**
 * Whether an identifier names a variable initialised by a store creator; with `consistent`, only a `const` one. The
 * untyped half of eslint-plugin-svelte's checker: the template linter never has type information.
 */
export function createStoreChecker(context) {
  const storeVariables = new Map();
  for (const { node } of extractStoreReferences({ context })) {
    const declarator = node.parent;
    const isNamedDeclarator = declarator?.type === "VariableDeclarator" && declarator.id.type === "Identifier";
    if (!isNamedDeclarator) {
      continue;
    }

    const declaration = declarator.parent;
    if (declaration?.type !== "VariableDeclaration") {
      continue;
    }

    const variable = findVariable({
      context,
      node: declarator.id
    });
    if (variable) {
      storeVariables.set(variable, { isConst: declaration.kind === "const" });
    }
  }

  return (node, options) => {
    if (node.type !== "Identifier" || node.name.startsWith("$")) {
      return false;
    }

    const variable = findVariable({
      context,
      node
    });
    const info = variable && storeVariables.get(variable);
    if (!info) {
      return false;
    }

    return options?.consistent ? info.isConst : true;
  };
}
