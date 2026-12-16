import { createVariableFinder } from "#template-lint/src/support/svelte/ast-utils.js";
import { iterateIdentifiers } from "#template-lint/src/support/svelte/pattern-identifiers.js";
import { shouldRun } from "#template-lint/src/support/svelte/svelte-context.js";

const CONDITIONS = [
  { svelteVersions: ["3/4"] },
  {
    svelteVersions: ["5"],
    runes: [false, "undetermined"]
  }
];
const IMMUTABLE_CONST_INITS = new Set(["FunctionExpression", "ArrowFunctionExpression", "Literal"]);

function isInRange({ range, node }) {
  return range[0] <= node.range[0] && node.range[1] <= range[1];
}

function* iterateRangeReferences({ scope, range }) {
  for (const variable of scope.variables) {
    for (const reference of variable.references) {
      if (
        isInRange({
          range,
          node: reference.identifier
        })
      ) {
        yield reference;
      }
    }
  }
}

function reportTargetOf(node) {
  const isPlainAssignment =
    node.body.type === "ExpressionStatement" &&
    node.body.expression.type === "AssignmentExpression" &&
    node.body.expression.operator === "=";
  return isPlainAssignment ? node.body.expression.right : node.body;
}

/** @type {import("eslint").Rule.RuleModule} */
export default {
  meta: {
    schema: [],
    messages: {
      immutable:
        "This statement is not reactive because all variables referenced in the reactive statement are immutable."
    },
    type: "suggestion"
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

    const { scopeManager } = context.sourceCode;
    const { globalScope } = scopeManager;
    const toplevelScope = scopeManager.scopes.find(scope => scope.type === "module") || globalScope;
    if (!globalScope || !toplevelScope) {
      return {};
    }

    const mutableByVariable = new WeakMap();

    function hasWriteReference({ findVariable, pattern }) {
      for (const identifier of iterateIdentifiers(pattern)) {
        const variable = findVariable(identifier);
        if (
          variable &&
          hasWrite({
            findVariable,
            variable
          })
        ) {
          return true;
        }
      }

      return false;
    }

    function hasWriteMember({ findVariable, expression }) {
      if (expression.type === "JSXIdentifier") {
        return false;
      }

      const { parent } = expression;
      switch (parent.type) {
        case "AssignmentExpression": {
          return parent.left === expression;
        }
        case "UpdateExpression": {
          return parent.argument === expression;
        }
        case "UnaryExpression": {
          return parent.operator === "delete" && parent.argument === expression;
        }
        case "MemberExpression": {
          return (
            parent.object === expression &&
            hasWriteMember({
              findVariable,
              expression: parent
            })
          );
        }
        case "SvelteDirective": {
          return parent.kind === "Binding" && parent.expression === expression;
        }
        case "SvelteEachBlock": {
          return (
            parent.context !== null &&
            parent.expression === expression &&
            hasWriteReference({
              findVariable,
              pattern: parent.context
            })
          );
        }
        default: {
          return false;
        }
      }
    }

    function hasWrite({ findVariable, variable }) {
      const definitionIds = variable.defs.map(definition => definition.name);
      for (const reference of variable.references) {
        const isOwnDefinition = definitionIds.some(definitionId =>
          isInRange({
            range: definitionId.range,
            node: reference.identifier
          })
        );
        const isOuterWrite = reference.isWrite() && !isOwnDefinition;
        if (isOuterWrite) {
          return true;
        }

        if (
          hasWriteMember({
            findVariable,
            expression: reference.identifier
          })
        ) {
          return true;
        }
      }

      return false;
    }

    function isMutableDefinition({ definition, variable }) {
      if (definition.type === "ImportBinding") {
        return false;
      }

      if (definition.node.type === "AssignmentExpression") {
        return true;
      }

      if (definition.type !== "Variable") {
        return false;
      }

      const declaration = definition.parent;
      if (declaration.kind === "const") {
        const isImmutableInit = definition.node.init && IMMUTABLE_CONST_INITS.has(definition.node.init.type);
        if (isImmutableInit) {
          return false;
        }
      } else {
        const exportDeclaration = declaration.parent;
        const isProp =
          exportDeclaration?.type === "ExportNamedDeclaration" && exportDeclaration.declaration === declaration;
        if (isProp) {
          return true;
        }
      }

      return hasWrite({
        findVariable: createVariableFinder(context),
        variable
      });
    }

    function isMutableVariable(variable) {
      const cached = mutableByVariable.get(variable);
      if (cached != null) {
        return cached;
      }

      if (!variable.defs.length) {
        return true;
      }

      const isMutable = variable.defs.some(definition =>
        isMutableDefinition({
          definition,
          variable
        })
      );
      mutableByVariable.set(variable, isMutable);
      return isMutable;
    }

    function isMutableVariableReference(reference) {
      const isStoreOrUnknown = reference.identifier.name.startsWith("$") || !reference.resolved;
      if (isStoreOrUnknown) {
        return true;
      }

      return isMutableVariable(reference.resolved);
    }

    return {
      SvelteReactiveStatement(node) {
        for (const reference of iterateRangeReferences({
          scope: toplevelScope,
          range: node.range
        })) {
          if (reference.isWriteOnly()) {
            continue;
          }

          if (isMutableVariableReference(reference)) {
            return;
          }
        }

        for (const through of toplevelScope.through) {
          if (
            !isInRange({
              range: node.range,
              node: through.identifier
            })
          ) {
            continue;
          }

          const isUnknown = through.identifier.name.startsWith("$$") || through.resolved == null;
          if (isUnknown) {
            return;
          }
        }

        context.report({
          node: reportTargetOf(node),
          messageId: "immutable"
        });
      }
    };
  }
};
