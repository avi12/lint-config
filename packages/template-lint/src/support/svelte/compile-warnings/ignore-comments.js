const SVELTE_IGNORE_PATTERN = /^\s*svelte-ignore\s+/u;
const PARENTHETICAL_NOTE_PATTERN = /\([^)]*\)/gu;
const SEPARATOR_PATTERN = /\s*[\s,]\s*/gu;
const RUNES_MODE_CODE_PATTERN = /[\w$-]+(,)?/gu;
const JS_COMMENT_PREFIX_LENGTH = "/*".length;
const HTML_COMMENT_PREFIX_LENGTH = "<!--".length;
const HTML_COMMENT_SUFFIX_LENGTH = "-->".length;
const V5_REPLACEMENTS = {
  "non-top-level-reactive-declaration": "reactive_declaration_invalid_placement",
  "module-script-reactive-declaration": "reactive_declaration_module_script",
  "empty-block": "block_empty",
  "avoid-is": "attribute_avoid_is",
  "invalid-html-attribute": "attribute_invalid_property_name",
  "a11y-structure": "a11y_figcaption_parent",
  "illegal-attribute-character": "attribute_illegal_colon",
  "invalid-rest-eachblock-binding": "bind_invalid_each_rest",
  "unused-export-let": "export_let_unused"
};

/** Warnings Svelte 5 raises at runtime, so the compiler never sees them used */
export const RUNTIME_WARNING_CODES = new Set([
  "await_reactivity_loss",
  "await_waterfall",
  "binding_property_non_reactive",
  "hydration_attribute_changed",
  "hydration_html_changed",
  "ownership_invalid_binding",
  "ownership_invalid_mutation",
  "state_snapshot_uncloneable"
]);

function getRunesModeCodeStarts(codeList) {
  const starts = new Set();
  for (const match of codeList.matchAll(RUNES_MODE_CODE_PATTERN)) {
    starts.add(match.index);

    if (!match[1]) {
      break;
    }
  }

  return starts;
}

function hasMissingCodeIgnore(codeList) {
  return !codeList.replace(PARENTHETICAL_NOTE_PATTERN, "").trim();
}

function ignoreItemOf({ code, readInRunesMode, range, token }) {
  return {
    code,
    codeForV5: V5_REPLACEMENTS[code] || code.replace(/-/gu, "_"),
    readInRunesMode,
    range,
    token
  };
}

function extractSvelteIgnore({ startIndex, token, codeList, ignoreStart }) {
  const start = startIndex + ignoreStart;
  const results = [];
  const runesModeCodeStarts = getRunesModeCodeStarts(codeList);
  const processedCodeList = codeList.replace(PARENTHETICAL_NOTE_PATTERN, match => " ".repeat(match.length));
  let lastSeparatorEnd = 0;
  for (const separator of processedCodeList.matchAll(SEPARATOR_PATTERN)) {
    const code = processedCodeList.slice(lastSeparatorEnd, separator.index);
    if (code) {
      results.push(
        ignoreItemOf({
          code,
          readInRunesMode: runesModeCodeStarts.has(lastSeparatorEnd),
          range: [start + lastSeparatorEnd, start + separator.index],
          token
        })
      );
    }

    lastSeparatorEnd = separator.index + separator[0].length;
  }

  if (!results.length) {
    results.push(
      ignoreItemOf({
        code: processedCodeList,
        readInRunesMode: runesModeCodeStarts.has(0),
        range: [start, start + processedCodeList.length],
        token
      })
    );
  }

  return results;
}

function itemsOf({ text, token, startIndex }) {
  const match = SVELTE_IGNORE_PATTERN.exec(text);
  if (!match) {
    return [];
  }

  const ignoreStart = match.index + match[0].length;
  const codeList = text.slice(ignoreStart);
  if (hasMissingCodeIgnore(codeList)) {
    return [
      {
        range: token.range,
        code: null,
        token
      }
    ];
  }

  return extractSvelteIgnore({
    startIndex,
    token,
    codeList,
    ignoreStart
  });
}

/** Every `svelte-ignore` code in the file's script and HTML comments, last first */
export function getSvelteIgnoreItems(context) {
  const { sourceCode } = context;
  const ignoreComments = [];
  for (const comment of sourceCode.getAllComments()) {
    ignoreComments.push(
      ...itemsOf({
        text: comment.value,
        token: comment,
        startIndex: comment.range[0] + JS_COMMENT_PREFIX_LENGTH
      })
    );
  }

  for (const token of sourceCode.ast.tokens) {
    if (token.type !== "HTMLComment") {
      continue;
    }

    ignoreComments.push(
      ...itemsOf({
        text: token.value.slice(HTML_COMMENT_PREFIX_LENGTH, -HTML_COMMENT_SUFFIX_LENGTH),
        token,
        startIndex: token.range[0] + HTML_COMMENT_PREFIX_LENGTH
      })
    );
  }

  ignoreComments.sort((left, right) => right.range[0] - left.range[0]);
  return ignoreComments;
}
