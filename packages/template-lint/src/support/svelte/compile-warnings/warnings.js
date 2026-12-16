import { isOpeningParenToken } from "@eslint-community/eslint-utils";
import * as compiler from "svelte/compiler";

import { findAttribute } from "#template-lint/src/support/svelte/ast-utils.js";
import { getLangValue, isTypeScriptLang } from "#template-lint/src/support/svelte/script-lang.js";

import { getSvelteIgnoreItems } from "./ignore-comments.js";
import { getNodeByRangeIndex } from "./node-by-index.js";
import { RemapContext } from "./remap.js";
import { transformScript } from "./script-transform.js";

const CSS_WARN_CODES = new Set([
  "css-unused-selector",
  "css_unused_selector",
  "css-invalid-global",
  "css-invalid-global-selector"
]);
const IGNORABLE_ELEMENT_TYPES = new Set([
  "SvelteElement",
  "SvelteIfBlock",
  "SvelteKeyBlock",
  "SvelteEachBlock",
  "SvelteAwaitBlock"
]);
const IGNORE_PARENT_TYPES = new Set(["SvelteElement", "SvelteIfBlock", "SvelteKeyBlock", "SvelteEachBlock"]);
const AWAIT_BRANCH_TYPES = new Set(["SvelteAwaitPendingBlock", "SvelteAwaitThenBlock", "SvelteAwaitCatchBlock"]);
const COMMENT_TYPES = new Set(["HTMLComment", "Block", "Line"]);
const TRAILING_COMMENT_GAP = /[\t ),]/u;
const NON_WHITESPACE = /[^\t\n\r ]/gu;
const cache = new WeakMap();

function isComment(token) {
  return COMMENT_TYPES.has(token.type);
}

function isJsNode(node) {
  return node.type !== "Program" && !node.type.startsWith("Svelte");
}

/** The comments right before `node`, back to the previous code token */
function extractLeadingComments({ sourceCode, node }) {
  const beforeToken = sourceCode.getTokenBefore(node, {
    includeComments: false,
    filter: token => !isOpeningParenToken(token) && token.type !== "HTMLText" && token.type !== "HTMLComment"
  });
  if (beforeToken) {
    return sourceCode.getTokensBetween(beforeToken, node, { includeComments: true }).filter(isComment);
  }

  return sourceCode.getTokensBefore(node, { includeComments: true }).filter(isComment);
}

function* nonCssStyleElements(sourceCode) {
  for (const node of sourceCode.ast.body) {
    if (node.type !== "SvelteStyleElement") {
      continue;
    }

    const lang = getLangValue(node);
    const isOtherLanguage = lang != null && lang.toLowerCase() !== "css";
    if (isOtherLanguage) {
      yield node;
    }
  }
}

function buildStrippedText({ sourceCode, ignoreComments, stripStyleTokens }) {
  const baseText = sourceCode.text;
  const stripTokens = new Set([...ignoreComments.map(item => item.token), ...stripStyleTokens]);
  if (!stripTokens.size) {
    return baseText;
  }

  let code = "";
  let start = 0;
  for (const token of [...stripTokens].toSorted((left, right) => left.range[0] - right.range[0])) {
    code += baseText.slice(start, token.range[0]) + baseText.slice(...token.range).replace(NON_WHITESPACE, " ");
    [, start] = token.range;
  }

  return code + baseText.slice(start);
}

function isUseTypeScript(sourceCode) {
  if (sourceCode.parserServices.esTreeNodeToTSNodeMap) {
    return true;
  }

  return sourceCode.ast.body.some(node => node.type === "SvelteScriptElement" && isTypeScriptLang(getLangValue(node)));
}

function* transformScripts({ sourceCode, text }) {
  if (!isUseTypeScript(sourceCode)) {
    return;
  }

  for (const node of sourceCode.ast.body) {
    if (node.type !== "SvelteScriptElement") {
      continue;
    }

    const result = transformScript({
      node,
      text
    });
    if (result) {
      yield result;
    }
  }
}

function isSvelteOptionsWith({ program, attributeNames }) {
  return program.body.some(
    node =>
      node.type === "SvelteElement" &&
      node.kind === "special" &&
      node.name.name === "svelte:options" &&
      attributeNames.some(name =>
        Boolean(
          findAttribute({
            node,
            name
          })
        )
      )
  );
}

function getWarningsFromCode({ code, sourceCode }) {
  const program = sourceCode.ast;
  try {
    const result = compiler.compile(code, {
      runes: undefined,
      experimental: {
        async: undefined
      },
      generate: false,
      ...(isSvelteOptionsWith({
        program,
        attributeNames: ["tag", "customElement"]
      })
        ? { customElement: true }
        : {})
    });
    return {
      warnings: result.warnings,
      kind: "warn",
      runes: result.metadata?.runes
    };
  } catch (error) {
    return {
      warnings: [
        {
          code: error.code,
          message: error.message,
          start: error.start,
          end: error.end
        }
      ],
      kind: "error"
    };
  }
}

function getIgnoreParent(node) {
  if (!IGNORABLE_ELEMENT_TYPES.has(node.type)) {
    return null;
  }

  const { parent } = node;
  if (parent.type === "SvelteElseBlock" || AWAIT_BRANCH_TYPES.has(parent.type)) {
    return parent.parent;
  }

  return IGNORE_PARENT_TYPES.has(parent.type) ? parent : null;
}

function createIgnoreMatcher({ sourceCode, ignoreComments }) {
  const unusedIgnores = new Set(ignoreComments);
  const remainingWarnings = new Set();

  function isTrailingComment(comment) {
    if (comment.type !== "Line" && comment.type !== "Block") {
      return false;
    }

    const { text } = sourceCode;
    const [commentStart] = comment.range;
    let index = commentStart;
    while (index > 0 && TRAILING_COMMENT_GAP.test(text[index - 1])) {
      index--;
    }

    for (; index > 0 && index <= commentStart; index++) {
      for (
        let node = getNodeByRangeIndex({
          sourceCode,
          index: index - 1
        });
        node && isJsNode(node);
        node = node.parent
      ) {
        if (node.range[1] === index) {
          return true;
        }
      }
    }

    return false;
  }

  function checkComments({ warning, node }) {
    for (const comment of extractLeadingComments({
      sourceCode,
      node
    }).toReversed()) {
      if (isTrailingComment(comment)) {
        continue;
      }

      const ignoreItem = ignoreComments.find(
        item => item.token === comment && (item.code === warning.code || item.codeForV5 === warning.code)
      );
      if (ignoreItem) {
        unusedIgnores.delete(ignoreItem);
        remainingWarnings.delete(warning);
        break;
      }
    }
  }

  return {
    unusedIgnores,
    remainingWarnings,
    checkComments
  };
}

function getWarningIndexes({ sourceCode, warning }) {
  return {
    start: warning.start && sourceCode.getIndexFromLoc(warning.start),
    end: warning.end && sourceCode.getIndexFromLoc(warning.end)
  };
}

function getWarningTargetNode({ sourceCode, index }) {
  for (
    let node = getNodeByRangeIndex({
      sourceCode,
      index
    });
    node;
    node = node.parent || null
  ) {
    if (node.type === "SvelteElement" || node.type === "SvelteStyleElement") {
      return node;
    }

    if (!node.parent) {
      return null;
    }

    if (node.parent.type === "Program" || node.parent.type === "SvelteScriptElement") {
      return node;
    }
  }

  return null;
}

function getWarningNode({ sourceCode, warning }) {
  const { start, end } = getWarningIndexes({
    sourceCode,
    warning
  });
  if (start != null) {
    const node = getWarningTargetNode({
      sourceCode,
      index: start
    });
    if (node) {
      return node;
    }

    if (end != null) {
      return getWarningTargetNode({
        sourceCode,
        index: Math.floor(start + (end - start) / 2)
      });
    }
  }

  return end == null
    ? null
    : getWarningTargetNode({
        sourceCode,
        index: end
      });
}

function* iterateNestedScriptNodes({ sourceCode, warning }) {
  const { start } = getWarningIndexes({
    sourceCode,
    warning
  });
  if (start == null) {
    return;
  }

  for (
    let node = getNodeByRangeIndex({
      sourceCode,
      index: start
    });
    node && isJsNode(node) && node.parent && node.parent.type !== "Program";
    node = node.parent
  ) {
    yield node;
  }
}

function processIgnore({ warnings, kind, stripStyleElements, ignoreComments, sourceCode }) {
  if (kind === "error") {
    return {
      warnings,
      unusedIgnores: ignoreComments
    };
  }

  const { unusedIgnores, remainingWarnings, checkComments } = createIgnoreMatcher({
    sourceCode,
    ignoreComments
  });
  for (const warning of warnings) {
    remainingWarnings.add(warning);
  }

  for (const warning of warnings) {
    if (!warning.code) {
      continue;
    }

    for (const node of iterateNestedScriptNodes({
      sourceCode,
      warning
    })) {
      checkComments({
        warning,
        node
      });
    }

    for (
      let node = getWarningNode({
        sourceCode,
        warning
      });
      node;
      node = getIgnoreParent(node)
    ) {
      checkComments({
        warning,
        node
      });
    }
  }

  for (const node of stripStyleElements) {
    for (const comment of extractLeadingComments({
      sourceCode,
      node
    }).toReversed()) {
      const ignoreItem = ignoreComments.find(
        item => item.token === comment && (CSS_WARN_CODES.has(item.code) || CSS_WARN_CODES.has(item.codeForV5))
      );
      if (ignoreItem) {
        unusedIgnores.delete(ignoreItem);
        break;
      }
    }
  }

  return {
    warnings: [...remainingWarnings],
    unusedIgnores: [...unusedIgnores]
  };
}

function remappedWarnings({ warnings, remapContext }) {
  return warnings.map(warning => {
    let loc = null;
    function getLoc() {
      loc ??= remapContext.remapLocs(warning);
      return loc;
    }
    return {
      code: warning.code,
      message: warning.message,
      get start() {
        return getLoc().start;
      },
      get end() {
        return getLoc().end;
      }
    };
  });
}

function compileWarningsOf(sourceCode) {
  const stripStyleElements = [...nonCssStyleElements(sourceCode)];
  const stripStyleTokens = stripStyleElements.flatMap(element => element.children);
  const ignoreComments = getSvelteIgnoreItems({ sourceCode }).filter(item => item.code != null);
  const text = buildStrippedText({
    sourceCode,
    ignoreComments,
    stripStyleTokens
  });
  const transformResults = [
    ...transformScripts({
      sourceCode,
      text
    })
  ];
  if (!transformResults.length) {
    const { warnings, kind, runes } = getWarningsFromCode({
      code: text,
      sourceCode
    });
    return {
      ...processIgnore({
        warnings,
        kind,
        stripStyleElements,
        ignoreComments,
        sourceCode
      }),
      kind,
      stripStyleElements,
      runes
    };
  }

  const remapContext = new RemapContext({
    text,
    sourceCode
  });
  for (const result of transformResults.toSorted((left, right) => left.inputRange[0] - right.inputRange[0])) {
    remapContext.appendOriginal(result.inputRange[0]);
    remapContext.appendTranspile(result);
  }

  const { warnings, kind, runes } = getWarningsFromCode({
    code: remapContext.postprocess(),
    sourceCode
  });
  return {
    ...processIgnore({
      warnings: remappedWarnings({
        warnings,
        remapContext
      }),
      kind,
      stripStyleElements,
      ignoreComments,
      sourceCode
    }),
    kind,
    stripStyleElements,
    runes
  };
}

/**
 * eslint-plugin-svelte's `getSvelteCompileWarnings` for Svelte 5: compiles the component (TypeScript scripts
 * transpiled first) and matches each warning to the `svelte-ignore` comments that silence it. Styles in another
 * language are stripped, as the plugin does when their preprocessor is not set up.
 */
export function getSvelteCompileWarnings(context) {
  const { sourceCode } = context;
  if (!cache.has(sourceCode.ast)) {
    cache.set(sourceCode.ast, compileWarningsOf(sourceCode));
  }

  return cache.get(sourceCode.ast);
}
