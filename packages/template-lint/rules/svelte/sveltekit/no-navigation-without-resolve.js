import { getStaticValue, ReferenceTracker } from "@eslint-community/eslint-utils";

import { findVariable, getScope } from "#template-lint/src/support/svelte/ast-utils.js";
import { createResolver, isValueAllowed } from "#template-lint/src/support/svelte/navigation-values.js";
import { shouldRunInKit } from "#template-lint/src/support/svelte/svelte-kit-context.js";

const CONDITIONS = [{ svelteKitVersions: ["1.0.0-next", "1", "2", "3"] }];
const NAVIGATION_FUNCTIONS = ["goto", "pushState", "replaceState"];
const WHITESPACE = /\s+/u;
const UNKNOWN_VALUE = "\0";
const EXTERNAL = "external";

function extractResolveReferences({ referenceTracker, context }) {
  const references = new Set();
  const traceMap = {
    "$app/paths": {
      [ReferenceTracker.ESM]: true,
      asset: {
        [ReferenceTracker.READ]: true
      },
      resolve: {
        [ReferenceTracker.READ]: true
      }
    }
  };
  for (const { node } of referenceTracker.iterateEsmReferences(traceMap)) {
    if (node.type === "ImportSpecifier") {
      const variable = findVariable({
        context,
        node: node.local
      });
      const identifiers = (variable?.references ?? [])
        .map(reference => reference.identifier)
        .filter(identifier => identifier.type === "Identifier");
      for (const identifier of identifiers) {
        references.add(identifier);
      }

      continue;
    }

    const isResolveMember =
      node.type === "MemberExpression" && node.property.type === "Identifier" && node.property.name === "resolve";
    if (isResolveMember) {
      references.add(node.property);
    }
  }

  return references;
}

function extractNavigationCalls(referenceTracker) {
  const traceMap = {
    "$app/navigation": {
      [ReferenceTracker.ESM]: true
    }
  };
  for (const name of NAVIGATION_FUNCTIONS) {
    traceMap["$app/navigation"][name] = { [ReferenceTracker.CALL]: true };
  }

  const calls = Object.fromEntries(NAVIGATION_FUNCTIONS.map(name => [name, []]));
  for (const { node, path } of referenceTracker.iterateEsmReferences(traceMap)) {
    calls[path.at(-1)]?.push(node);
  }

  return calls;
}

function hasRelExternal({ context, element }) {
  const relAttribute = element.attributes.find(
    attribute =>
      (attribute.type === "SvelteAttribute" || attribute.type === "SvelteShorthandAttribute") &&
      attribute.key.name === "rel"
  );
  if (relAttribute === undefined) {
    return false;
  }

  function expressionValue(expression) {
    const value = getStaticValue(
      expression,
      getScope({
        context,
        node: expression
      })
    );
    if (typeof value?.value === "string") {
      return value.value;
    }

    if (expression.type !== "TemplateLiteral") {
      return UNKNOWN_VALUE;
    }

    return expression.quasis
      .map((quasi, i) => {
        const embedded = expression.expressions[i];
        return (quasi.value.cooked ?? quasi.value.raw) + (embedded === undefined ? "" : expressionValue(embedded));
      })
      .join("");
  }

  const value =
    relAttribute.type === "SvelteShorthandAttribute"
      ? expressionValue(relAttribute.value)
      : relAttribute.value
          .map(part => (part.type === "SvelteLiteral" ? part.value : expressionValue(part.expression)))
          .join("");
  return value.split(WHITESPACE).includes(EXTERNAL);
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [
      {
        type: "object",
        properties: {
          ignoreGoto: {
            type: "boolean"
          },
          ignoreLinks: {
            type: "boolean"
          },
          ignorePushState: {
            type: "boolean"
          },
          ignoreReplaceState: {
            type: "boolean"
          }
        },
        additionalProperties: false
      }
    ],
    messages: {
      gotoWithoutResolve: "Unexpected goto() call without resolve().",
      linkWithoutResolve: "Unexpected href link without resolve().",
      pushStateWithoutResolve: "Unexpected pushState() call without resolve().",
      replaceStateWithoutResolve: "Unexpected replaceState() call without resolve()."
    },
    type: "suggestion",
    conditions: CONDITIONS
  },
  create(context) {
    if (
      !shouldRunInKit({
        context,
        conditions: CONDITIONS
      })
    ) {
      return {};
    }

    const options = context.options[0] ?? {};
    let resolveReferences = new Set();

    function isAllowed({ value, config }) {
      return isValueAllowed({
        resolver: createResolver(context),
        resolveReferences,
        config,
        value
      });
    }

    function checkCall({ call, messageId, config }) {
      const isUnresolved =
        call.arguments.length > 0 &&
        !isAllowed({
          value: call.arguments[0],
          config
        });
      if (isUnresolved) {
        context.report({
          loc: call.arguments[0].loc,
          messageId
        });
      }
    }

    function checkLinkAttribute({ attribute, value }) {
      const element = attribute.parent.parent;
      const isAnchorHref =
        element.type === "SvelteElement" &&
        element.kind === "html" &&
        element.name.type === "SvelteName" &&
        element.name.name === "a" &&
        attribute.key.name === "href";
      const isUnresolved =
        isAnchorHref &&
        !hasRelExternal({
          context,
          element: attribute.parent
        }) &&
        !isAllowed({
          value,
          config: {
            allowAbsolute: true,
            allowFragment: true,
            allowNullish: true
          }
        });
      if (isUnresolved) {
        context.report({
          loc: attribute.loc,
          messageId: "linkWithoutResolve"
        });
      }
    }

    const checks = [
      {
        name: "goto",
        isIgnored: options.ignoreGoto,
        messageId: "gotoWithoutResolve",
        config: {}
      },
      {
        name: "pushState",
        isIgnored: options.ignorePushState,
        messageId: "pushStateWithoutResolve",
        config: {
          allowEmpty: true
        }
      },
      {
        name: "replaceState",
        isIgnored: options.ignoreReplaceState,
        messageId: "replaceStateWithoutResolve",
        config: {
          allowEmpty: true
        }
      }
    ];
    const visitor = {
      Program() {
        const referenceTracker = new ReferenceTracker(context.sourceCode.scopeManager.globalScope);
        resolveReferences = extractResolveReferences({
          referenceTracker,
          context
        });
        const calls = extractNavigationCalls(referenceTracker);
        for (const { name, isIgnored, messageId, config } of checks) {
          for (const call of isIgnored ? [] : calls[name]) {
            checkCall({
              call,
              messageId,
              config
            });
          }
        }
      }
    };
    if (options.ignoreLinks) {
      return visitor;
    }

    return {
      ...visitor,
      SvelteShorthandAttribute(node) {
        checkLinkAttribute({
          attribute: node,
          value: node.value
        });
      },
      SvelteAttribute(node) {
        if (node.value.length > 0) {
          const [first] = node.value;
          checkLinkAttribute({
            attribute: node,
            value: first.type === "SvelteMustacheTag" ? first.expression : first
          });
        }
      }
    };
  }
};
