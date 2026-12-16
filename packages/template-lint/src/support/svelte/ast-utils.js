import * as eslintUtils from "@eslint-community/eslint-utils";

/** Whether two nodes have the same token types and values */
export function equalTokens({ left, right, sourceCode }) {
  const tokensLeft = sourceCode.getTokens(left);
  const tokensRight = sourceCode.getTokens(right);
  if (tokensLeft.length !== tokensRight.length) {
    return false;
  }

  return tokensLeft.every((token, i) => token.type === tokensRight[i].type && token.value === tokensRight[i].value);
}

/** The innermost scope holding `currentNode`, skipping function-expression-name scopes */
export function getScope({ context, node: currentNode }) {
  const { scopeManager } = context.sourceCode;
  for (let node = currentNode; node; node = node.parent || null) {
    const scope = scopeManager.acquire(node, false);
    if (!scope) {
      continue;
    }

    return scope.type === "function-expression-name" ? scope.childScopes[0] : scope;
  }

  return scopeManager.scopes[0];
}

/** The variable an identifier refers to, falling back to the store behind a `$store` name */
export function findVariable({ context, node }) {
  const scope = getScope({
    context,
    node
  });
  const initialScope = eslintUtils.getInnermostScope(scope, node);
  const variable = eslintUtils.findVariable(initialScope, node);
  const isStoreFallbackNeeded = !variable && node.name.startsWith("$");
  if (!isStoreFallbackNeeded) {
    return variable;
  }

  return eslintUtils.findVariable(initialScope, node.name.slice(1));
}

/** `findVariable` that returns null for an identifier it has already resolved, to stop cyclic lookups */
export function createVariableFinder(context) {
  const visited = new Set();
  return node => {
    if (visited.has(node)) {
      return null;
    }

    visited.add(node);
    return findVariable({
      context,
      node
    });
  };
}

/** Whether `needle` is `haystack` or one of its descendants */
export function isIn({ needle, haystack }) {
  for (let node = needle; node; node = node.parent) {
    if (node === haystack) {
      return true;
    }
  }

  return false;
}

/** The plain attribute called `name` on an element or start tag */
export function findAttribute({ node, name }) {
  const startTag = node.type === "SvelteStartTag" ? node : node.startTag;
  return (
    startTag.attributes.find(attribute => attribute.type === "SvelteAttribute" && attribute.key.name === name) ?? null
  );
}

/** Whether a `<script>` element is the module script (`module` or `context="module"`) */
export function isModuleScript(node) {
  if (
    findAttribute({
      node,
      name: "module"
    })
  ) {
    return true;
  }

  const contextAttribute = findAttribute({
    node,
    name: "context"
  });
  const contextValue = contextAttribute?.value.length === 1 && contextAttribute.value[0];
  return Boolean(contextValue && contextValue.type === "SvelteLiteral" && contextValue.value === "module");
}

function getSimpleNameFromNode({ node, context }) {
  if (node.type === "Identifier" || node.type === "SvelteName") {
    return node.name;
  }

  const isMemberName =
    node.type === "SvelteMemberExpressionName" || (node.type === "MemberExpression" && !node.computed);
  if (isMemberName) {
    return `${getSimpleNameFromNode({
      node: node.object,
      context
    })}.${getSimpleNameFromNode({
      node: node.property,
      context
    })}`;
  }

  if (!context) {
    throw new Error("Rule context is required");
  }

  return context.sourceCode.getText(node);
}

/** An element's tag name */
export function getNodeName(node) {
  return getSimpleNameFromNode({ node: node.name });
}

const DIRECTIVE_NAMES = {
  Action: "use",
  Animation: "animate",
  Binding: "bind",
  Class: "class",
  EventHandler: "on",
  Let: "let",
  Ref: "ref"
};

/** A directive's prefix as written: `use`, `bind`, `in`, ... */
export function getDirectiveName(node) {
  if (node.kind === "Transition") {
    if (node.intro && node.outro) {
      return "transition";
    }

    return node.intro ? "in" : "out";
  }

  const name = DIRECTIVE_NAMES[node.kind];
  if (!name) {
    throw new Error("Unknown directive kind");
  }

  return name;
}

/** An attribute's key as written, with a directive's prefix and modifiers */
export function getAttributeKeyText({ node, context }) {
  switch (node.type) {
    case "SvelteAttribute":
    case "SvelteShorthandAttribute":
    case "SvelteGenericsDirective":
      return node.key.name;
    case "SvelteStyleDirective":
      return `style:${node.key.name.name}`;
    case "SvelteSpecialDirective":
      return node.kind;
    case "SvelteDirective": {
      const modifiers = node.key.modifiers.length ? `|${node.key.modifiers.join("|")}` : "";
      return `${getDirectiveName(node)}:${getSimpleNameFromNode({
        node: node.key.name,
        context
      })}${modifiers}`;
    }
    case "SvelteAttachTag":
      return "@attach";
    default:
      throw new Error(`Unknown node type: ${node.type}`);
  }
}

const BRACE_WRAPPED_TYPES = new Set([
  "SvelteMustacheTag",
  "SvelteShorthandAttribute",
  "SvelteSpreadAttribute",
  "SvelteDebugTag",
  "SvelteDeclarationTag",
  "SvelteRenderTag"
]);

/** The `{` and `}` tokens around a mustache or a directive's expression; null for shorthand or bare values */
export function getMustacheTokens({ node, sourceCode }) {
  if (BRACE_WRAPPED_TYPES.has(node.type)) {
    return {
      openToken: sourceCode.getFirstToken(node),
      closeToken: sourceCode.getLastToken(node)
    };
  }

  if (node.expression == null) {
    return null;
  }

  const isShorthand = node.key.range[0] <= node.expression.range[0] && node.expression.range[1] <= node.key.range[1];
  if (isShorthand) {
    return null;
  }

  let openToken = sourceCode.getTokenBefore(node.expression);
  let closeToken = sourceCode.getTokenAfter(node.expression);
  while (
    openToken &&
    closeToken &&
    eslintUtils.isOpeningParenToken(openToken) &&
    eslintUtils.isClosingParenToken(closeToken)
  ) {
    openToken = sourceCode.getTokenBefore(openToken);
    closeToken = sourceCode.getTokenAfter(closeToken);
  }

  const isBraced =
    openToken &&
    closeToken &&
    eslintUtils.isOpeningBraceToken(openToken) &&
    eslintUtils.isClosingBraceToken(closeToken);
  return isBraced
    ? {
        openToken,
        closeToken
      }
    : null;
}

function getAttributeValueRangeTokens({ attribute, sourceCode }) {
  const isPlain = attribute.type === "SvelteAttribute" || attribute.type === "SvelteStyleDirective";
  if (isPlain) {
    if (!attribute.value.length) {
      return null;
    }

    return {
      firstToken: sourceCode.getFirstToken(attribute.value[0]),
      lastToken: sourceCode.getLastToken(attribute.value.at(-1))
    };
  }

  const tokens = getMustacheTokens({
    node: attribute,
    sourceCode
  });
  return tokens
    ? {
        firstToken: tokens.openToken,
        lastToken: tokens.closeToken
      }
    : null;
}

/** An attribute value's quote style (`double`, `single`, `unquoted`), range and outer tokens; null when malformed */
export function getAttributeValueQuoteAndRange({ attribute, sourceCode }) {
  const valueTokens = getAttributeValueRangeTokens({
    attribute,
    sourceCode
  });
  if (valueTokens == null) {
    return null;
  }

  const { firstToken: valueFirstToken, lastToken: valueLastToken } = valueTokens;
  const eqToken = sourceCode.getTokenAfter(attribute.key);
  const isInvalid = !eqToken || eqToken.value !== "=" || valueFirstToken.range[0] < eqToken.range[1];
  if (isInvalid) {
    return null;
  }

  const beforeTokens = sourceCode.getTokensBetween(eqToken, valueFirstToken);
  if (beforeTokens.length === 0) {
    return {
      quote: "unquoted",
      range: [valueFirstToken.range[0], valueLastToken.range[1]],
      firstToken: valueFirstToken,
      lastToken: valueLastToken
    };
  }

  const [beforeToken] = beforeTokens;
  const isQuote = beforeTokens.length === 1 && (beforeToken.value === '"' || beforeToken.value === "'");
  if (!isQuote) {
    return null;
  }

  const afterToken = sourceCode.getTokenAfter(valueLastToken);
  if (!afterToken || afterToken.value !== beforeToken.value) {
    return null;
  }

  return {
    quote: beforeToken.value === '"' ? "double" : "single",
    range: [beforeToken.range[0], afterToken.range[1]],
    firstToken: beforeToken,
    lastToken: afterToken
  };
}
