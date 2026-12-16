const COMMA_FILTER = { filter: token => token.value === "," };
const INCLUDE_COMMENTS = { includeComments: true };

/** eslint-plugin-unused-imports' check that a name is referenced from a JSDoc block comment */
export function isUsedInJSDoc({ name, sourceCode }) {
  const jsdocPattern = new RegExp(
    `(?:@(?:link|linkcode|linkplain|see)\\s+${name}\\b)|(?:\\{@(?:link|linkcode|linkplain)\\s+${name}\\b\\})|(?:[@{](?:type|typedef|param|returns?|template|augments|extends|implements)\\s+[^}]*\\b${name}\\b)`
  );
  return sourceCode.getAllComments().some(comment => comment.type === "Block" && jsdocPattern.test(comment.value));
}

function removeDeclaration({ fixer, declaration, sourceCode }) {
  const nextToken = sourceCode.getTokenAfter(declaration, INCLUDE_COMMENTS);
  const newLinesBetween = nextToken ? nextToken.loc.start.line - declaration.loc.start.line : 0;
  const endOfReplaceRange = nextToken ? nextToken.range[0] : declaration.range[1];
  const count = Math.max(0, newLinesBetween - 1);
  return [
    fixer.remove(declaration),
    fixer.replaceTextRange([declaration.range[1], endOfReplaceRange], "\n".repeat(count))
  ];
}

/** eslint-plugin-unused-imports' fix: drops one specifier, its comma and braces, or the whole declaration */
export function fixUnusedSpecifier({ specifier, sourceCode }) {
  return fixer => {
    const declaration = specifier.parent;
    if (!declaration) {
      return null;
    }

    const { specifiers } = declaration;
    if (specifiers.length === 1) {
      return removeDeclaration({
        fixer,
        declaration,
        sourceCode
      });
    }

    if (specifier !== specifiers.at(-1)) {
      const comma = sourceCode.getTokenAfter(specifier, COMMA_FILTER);
      const previous = sourceCode.getTokenBefore(specifier);
      return [fixer.removeRange([previous.range[1], specifier.range[0]]), fixer.remove(specifier), fixer.remove(comma)];
    }

    const namedCount = specifiers.filter(candidate => candidate.type === "ImportSpecifier").length;
    const commaBefore = sourceCode.getTokenBefore(specifier, COMMA_FILTER);
    if (namedCount === 1) {
      const closingBrace = sourceCode.getTokenAfter(specifier, { filter: token => token.value === "}" });
      return fixer.removeRange([commaBefore.range[0], closingBrace.range[1]]);
    }

    return fixer.removeRange([commaBefore.range[0], specifier.range[1]]);
  };
}
