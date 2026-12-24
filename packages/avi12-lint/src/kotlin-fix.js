const RAW_STRING = '"""';

/** How many `"""` a line holds; an odd count opens or closes a raw string. */
function rawQuotes(line) {
  return line.split(RAW_STRING).length - 1;
}

/**
 * The safe formatting fixes the native linter can promise, as ktlint's rules `no-trailing-spaces`,
 * `no-consecutive-blank-lines` and `final-newline` define them: trailing spaces and tabs go, a run of blank lines
 * shrinks to one, blank lines at the end go, and the file ends with exactly one newline. Lines inside a raw
 * string (`"""`) are content, so they stay as they are. An empty file stays empty, the line ending in use is kept. Pure.
 */
export function fixKotlinText(text) {
  if (text === "") {
    return text;
  }

  const eol = text.includes("\r\n") ? "\r\n" : "\n";
  const lines = text.split(/\r?\n/);
  const kept = [];
  let isRaw = false;
  let isBlankBefore = false;
  for (const line of lines) {
    const wasRaw = isRaw;
    if (rawQuotes(line) % 2 === 1) {
      isRaw = !isRaw;
    }

    const isContent = wasRaw || isRaw;
    const fixed = isContent ? line : line.replace(/[ \t]+$/, "");
    const isBlank = !isContent && fixed === "";
    const isRepeat = isBlank && isBlankBefore;
    isBlankBefore = isBlank;

    if (!isRepeat) {
      kept.push(fixed);
    }
  }

  while (kept.length > 0 && kept.at(-1) === "") {
    kept.pop();
  }

  return kept.length === 0 ? "" : `${kept.join(eol)}${eol}`;
}

/** Applies `fixKotlinText` to `files` through `read` and `write`; gives the files that changed. */
export function fixKotlinFiles({ files, read, write }) {
  const changed = [];
  for (const file of files) {
    const before = read(file);
    const after = fixKotlinText(before);
    if (after !== before) {
      write(file, after);
      changed.push(file);
    }
  }

  return changed;
}
