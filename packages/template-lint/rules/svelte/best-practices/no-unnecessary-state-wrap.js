import { ReferenceTracker } from "@eslint-community/eslint-utils";

import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  {
    svelteVersions: ["5"],
    runes: [true, "undetermined"]
  }
];
const REACTIVE_CLASSES = ["SvelteSet", "SvelteMap", "SvelteURL", "SvelteURLSearchParams", "SvelteDate", "MediaQuery"];
const STATE_RUNE = "$state";

function isStateCall(node) {
  return node?.type === "CallExpression" && node.callee.type === "Identifier" && node.callee.name === STATE_RUNE;
}

function namedDeclaratorIdOf(node) {
  const isNamedDeclarator = node?.type === "VariableDeclarator" && node.id.type === "Identifier";
  return isNamedDeclarator ? node.id : null;
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [
      {
        type: "object",
        properties: {
          additionalReactiveClasses: {
            type: "array",
            items: {
              type: "string"
            },
            uniqueItems: true
          },
          allowReassign: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      unnecessaryStateWrap: "{{className}} is already reactive, $state wrapping is unnecessary.",
      suggestRemoveStateWrap: "Remove unnecessary $state wrapping"
    },
    type: "suggestion",
    hasSuggestions: true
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

    const { additionalReactiveClasses = [], allowReassign = false } = context.options[0] ?? {};
    const { sourceCode } = context;
    const { globalScope } = sourceCode.scopeManager;
    if (globalScope == null) {
      return {};
    }

    const traceMap = Object.fromEntries(
      REACTIVE_CLASSES.map(reactiveClass => [
        reactiveClass,
        {
          [ReferenceTracker.CALL]: true,
          [ReferenceTracker.CONSTRUCT]: true
        }
      ])
    );
    const referenceTracker = new ReferenceTracker(globalScope);
    const trackedReferences = [
      ...referenceTracker.iterateEsmReferences({
        "svelte/reactivity": {
          [ReferenceTracker.ESM]: true,
          ...traceMap
        }
      })
    ].map(({ node, path }) => ({
      node,
      name: path.at(-1)
    }));

    function isReassigned(identifier) {
      const references = sourceCode.scopeManager
        .getDeclaredVariables(identifier.parent)
        .flatMap(variable => variable.references);
      return references.some(reference => reference.isWrite() && reference.identifier !== identifier);
    }

    function reportUnnecessaryStateWrap({ stateNode, targetNode, className, identifier }) {
      if (allowReassign && identifier && isReassigned(identifier)) {
        return;
      }

      context.report({
        node: targetNode,
        messageId: "unnecessaryStateWrap",
        data: {
          className
        },
        suggest: [
          {
            messageId: "suggestRemoveStateWrap",
            fix: fixer => fixer.replaceText(stateNode, sourceCode.getText(targetNode))
          }
        ]
      });
    }

    return {
      CallExpression(node) {
        if (node.callee.type !== "Identifier" || node.callee.name !== STATE_RUNE) {
          return;
        }

        for (const argument of node.arguments) {
          const isNamedInstance =
            (argument.type === "NewExpression" || argument.type === "CallExpression") &&
            argument.callee.type === "Identifier";
          const isAdditionalClass = isNamedInstance && additionalReactiveClasses.includes(argument.callee.name);
          if (!isAdditionalClass) {
            continue;
          }

          const identifier = namedDeclaratorIdOf(node.parent);
          if (identifier) {
            reportUnnecessaryStateWrap({
              stateNode: node,
              targetNode: argument,
              className: argument.callee.name,
              identifier
            });
          }
        }
      },
      "Program:exit"() {
        for (const { node, name } of trackedReferences) {
          if (!isStateCall(node.parent)) {
            continue;
          }

          const identifier = namedDeclaratorIdOf(node.parent.parent);
          if (identifier) {
            reportUnnecessaryStateWrap({
              stateNode: node.parent,
              targetNode: node,
              className: name,
              identifier
            });
          }
        }
      }
    };
  }
};
