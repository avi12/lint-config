const PLACEHOLDER = /\{\{\s*([^{}\s]+)\s*\}\}/gu;

/** ESLint's `{{ name }}` message interpolation; an unknown name is left as written */
export function interpolate({ message, data }) {
  if (!data) {
    return message;
  }

  return message.replace(PLACEHOLDER, (whole, name) => (name in data ? String(data[name]) : whole));
}

function textFix({ range, text }) {
  return {
    range,
    text
  };
}

/** ESLint's fixer: each method returns one `{ range, text }` edit */
export const FIXER = {
  insertTextAfter: (nodeOrToken, text) =>
    textFix({
      range: [nodeOrToken.range[1], nodeOrToken.range[1]],
      text
    }),
  insertTextAfterRange: (range, text) =>
    textFix({
      range: [range[1], range[1]],
      text
    }),
  insertTextBefore: (nodeOrToken, text) =>
    textFix({
      range: [nodeOrToken.range[0], nodeOrToken.range[0]],
      text
    }),
  insertTextBeforeRange: (range, text) =>
    textFix({
      range: [range[0], range[0]],
      text
    }),
  remove: nodeOrToken =>
    textFix({
      range: nodeOrToken.range,
      text: ""
    }),
  removeRange: range =>
    textFix({
      range,
      text: ""
    }),
  replaceText: (nodeOrToken, text) =>
    textFix({
      range: nodeOrToken.range,
      text
    }),
  replaceTextRange: (range, text) =>
    textFix({
      range,
      text
    })
};

/** Folds the edits one report asked for into one edit over their combined range, as ESLint does */
function mergeEdits({ edits, text }) {
  const sorted = edits
    .filter(Boolean)
    .sort((left, right) => left.range[0] - right.range[0] || left.range[1] - right.range[1]);
  if (sorted.length <= 1) {
    return sorted[0] ?? null;
  }

  const start = sorted[0].range[0];
  let end = start;
  let merged = "";
  for (const edit of sorted) {
    const isOverlapping = edit.range[0] < end;
    if (isOverlapping) {
      throw new Error("a fix returned overlapping edits");
    }

    merged += text.slice(end, edit.range[0]) + edit.text;
    end = edit.range[1];
  }

  return {
    range: [start, end],
    text: merged
  };
}

/** Runs a report's `fix` and returns one edit or null */
export function resolveFix({ fix, text }) {
  if (!fix) {
    return null;
  }

  const result = fix(FIXER);
  if (!result) {
    return null;
  }

  const isIterable = typeof result[Symbol.iterator] === "function";
  return mergeEdits({
    edits: isIterable ? [...result] : [result],
    text
  });
}

/** Where a report points: its `loc`, else its node's `loc`, as 1-based line and 0-based column */
export function locationOf(descriptor) {
  const loc = descriptor.loc ?? descriptor.node?.loc;
  const isPoint = loc && "line" in loc;
  return isPoint
    ? {
        start: loc,
        end: loc
      }
    : loc;
}
