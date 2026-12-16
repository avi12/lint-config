import { fixUnusedSpecifier, isUsedInJSDoc } from "#template-lint/src/support/unused-imports/import-fixer.js";
import {
  collectUnusedImports,
  isTypeOnlyReference
} from "#template-lint/src/support/unused-imports/unused-variables.js";

const SPECIFIER_TYPE = /^Import(|Default|Namespace)Specifier$/u;

function locationOf(identifier) {
  const { start } = identifier.loc;
  return {
    start,
    end: {
      line: start.line,
      column: start.column + identifier.name.length
    }
  };
}

function reportUnused({ context, variable }) {
  const { sourceCode } = context;
  const isUsedOnlyAsType = variable.references.some(reference =>
    isTypeOnlyReference({
      variable,
      reference
    })
  );
  if (isUsedOnlyAsType) {
    return;
  }

  const [identifier] = variable.identifiers;
  const specifier = identifier.parent;
  const isSpecifier = specifier && SPECIFIER_TYPE.test(specifier.type);
  const isSkipped =
    !isSpecifier ||
    isUsedInJSDoc({
      name: identifier.name,
      sourceCode
    });
  if (isSkipped) {
    return;
  }

  const isWritten = variable.references.some(reference => reference.isWrite());
  context.report({
    node: identifier,
    loc: locationOf(identifier),
    messageId: "unusedVar",
    data: {
      varName: variable.name,
      action: isWritten ? "assigned a value" : "defined",
      additional: ""
    },
    fix: fixUnusedSpecifier({
      specifier,
      sourceCode
    })
  });
}

/** eslint-plugin-unused-imports `no-unused-imports`: reports and removes imports that are never used */
export default {
  meta: {
    type: "problem",
    fixable: "code",
    hasSuggestions: true,
    messages: {
      removeUnusedImportDeclaration: "Remove unused import declaration.",
      removeUnusedVar: 'Remove unused variable "{{varName}}".',
      unusedVar: "'{{varName}}' is {{action}} but never used{{additional}}.",
      usedIgnoredVar: "'{{varName}}' is marked as ignored but is used{{additional}}.",
      usedOnlyAsType: "'{{varName}}' is {{action}} but only used as a type{{additional}}."
    },
    schema: []
  },
  create(context) {
    return {
      "Program:exit"() {
        for (const variable of collectUnusedImports(context.sourceCode.scopeManager)) {
          reportUnused({
            context,
            variable
          });
        }
      }
    };
  }
};
