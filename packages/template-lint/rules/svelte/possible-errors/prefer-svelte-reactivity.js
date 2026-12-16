import { ReferenceTracker } from "@eslint-community/eslint-utils";

import { findVariable, isIn } from "#template-lint/src/support/svelte/ast-utils.js";
import { getSvelteContext, shouldRun, SvelteFileType } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  {
    svelteVersions: ["5"],
    svelteFileTypes: [SvelteFileType.COMPONENT, SvelteFileType.MODULE],
    runes: [true, "undetermined"]
  }
];

function callsOf(names) {
  return Object.fromEntries(names.map(name => [name, { [ReferenceTracker.CALL]: true }]));
}

function readsOf(names) {
  return Object.fromEntries(names.map(name => [name, { [ReferenceTracker.READ]: true }]));
}

const DATE_SETTERS = callsOf([
  "setDate",
  "setFullYear",
  "setHours",
  "setMilliseconds",
  "setMinutes",
  "setMonth",
  "setSeconds",
  "setTime",
  "setUTCDate",
  "setUTCFullYear",
  "setUTCHours",
  "setUTCMilliseconds",
  "setUTCMinutes",
  "setUTCMonth",
  "setUTCSeconds",
  "setYear"
]);
const URL_PARTS = readsOf([
  "hash",
  "host",
  "hostname",
  "href",
  "password",
  "pathname",
  "port",
  "protocol",
  "search",
  "username"
]);

function hasAnyReference({ referenceTracker, node, traceMap }) {
  return !referenceTracker.iteratePropertyReferences(node, traceMap).next().done;
}

function isUrlMutable({ referenceTracker, node }) {
  for (const { node: reference } of referenceTracker.iteratePropertyReferences(node, URL_PARTS)) {
    if (reference.parent.type === "AssignmentExpression" && reference.parent.left === reference) {
      return true;
    }
  }

  return false;
}

const CLASSES = {
  Date: {
    messageId: "mutableDateUsed",
    isMutable: ({ referenceTracker, node }) =>
      hasAnyReference({
        referenceTracker,
        node,
        traceMap: DATE_SETTERS
      })
  },
  Map: {
    messageId: "mutableMapUsed",
    isMutable: ({ referenceTracker, node }) =>
      hasAnyReference({
        referenceTracker,
        node,
        traceMap: callsOf(["clear", "delete", "set"])
      })
  },
  Set: {
    messageId: "mutableSetUsed",
    isMutable: ({ referenceTracker, node }) =>
      hasAnyReference({
        referenceTracker,
        node,
        traceMap: callsOf(["add", "clear", "delete"])
      })
  },
  URL: {
    messageId: "mutableURLUsed",
    isMutable: isUrlMutable
  },
  URLSearchParams: {
    messageId: "mutableURLSearchParamsUsed",
    isMutable: ({ referenceTracker, node }) =>
      hasAnyReference({
        referenceTracker,
        node,
        traceMap: callsOf(["append", "delete", "set", "sort"])
      })
  }
};
const CONSTRUCTORS = Object.fromEntries(
  Object.keys(CLASSES).map(name => [name, { [ReferenceTracker.CONSTRUCT]: true }])
);

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    type: "problem",
    schema: [],
    messages: {
      mutableDateUsed: "Found a mutable instance of the built-in Date class. Use SvelteDate instead.",
      mutableMapUsed: "Found a mutable instance of the built-in Map class. Use SvelteMap instead.",
      mutableSetUsed: "Found a mutable instance of the built-in Set class. Use SvelteSet instead.",
      mutableURLUsed: "Found a mutable instance of the built-in URL class. Use SvelteURL instead.",
      mutableURLSearchParamsUsed:
        "Found a mutable instance of the built-in URLSearchParams class. Use SvelteURLSearchParams instead."
    }
  },
  create(context) {
    if (
      !shouldRun({
        context,
        conditions: CONDITIONS
      })
    ) {
      return {};
    }

    const exportedVariables = [];

    function addDefinitionsOf(identifier) {
      for (const definition of findVariable({
        context,
        node: identifier
      })?.defs ?? []) {
        exportedVariables.push(definition.node);
      }
    }

    const isModule = getSvelteContext(context).svelteFileType === SvelteFileType.MODULE;
    const exportVisitors = isModule && {
      ExportNamedDeclaration(node) {
        if (node.declaration !== null) {
          exportedVariables.push(node.declaration);
        }

        for (const specifier of node.specifiers) {
          if (specifier.local.type === "Identifier") {
            addDefinitionsOf(specifier.local);
          }
        }
      },
      ExportDefaultDeclaration(node) {
        if (node.declaration.type === "Identifier") {
          addDefinitionsOf(node.declaration);
          return;
        }

        exportedVariables.push(node.declaration);
      }
    };

    return {
      ...exportVisitors,
      "Program:exit"() {
        const referenceTracker = new ReferenceTracker(context.sourceCode.scopeManager.globalScope);
        for (const { node, path } of referenceTracker.iterateGlobalReferences(CONSTRUCTORS)) {
          const { messageId, isMutable } = CLASSES[path[0]];
          for (const exportedVariable of exportedVariables) {
            if (
              isIn({
                needle: node,
                haystack: exportedVariable
              })
            ) {
              context.report({
                messageId,
                node
              });
            }
          }

          if (
            isMutable({
              referenceTracker,
              node
            })
          ) {
            context.report({
              messageId,
              node
            });
          }
        }
      }
    };
  }
};
