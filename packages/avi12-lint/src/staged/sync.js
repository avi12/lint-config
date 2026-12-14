import path from "node:path";

/** A Git mode of a submodule: it has no content to write. */
const GITLINK_MODE = "160000";

/**
 * The index entries of `git ls-files --stage -z` output, as a map from path to `{ mode, sha }`. Only stage 0 is kept,
 * so an unmerged index yields `conflicts`. Pure.
 */
export function parseIndex(text) {
  const entries = new Map();
  const conflicts = [];
  for (const record of text.split("\0").filter(Boolean)) {
    const tab = record.indexOf("\t");
    const [mode, sha, stage] = record.slice(0, tab).split(" ");
    const file = record.slice(tab + 1);
    if (stage !== "0") {
      conflicts.push(file);
      continue;
    }

    if (mode !== GITLINK_MODE) {
      entries.set(file, {
        mode,
        sha
      });
    }
  }

  return {
    entries,
    conflicts: [...new Set(conflicts)]
  };
}

/**
 * The ignored paths a staged tree links to (dependencies, build output, generated files: what a check needs and nobody
 * stages), from `git ls-files --others --ignored --exclude-standard --directory -z`. A folder ends with `/` and becomes a
 * junction; a file is copied. Paths inside `.git` are never linked. Pure.
 */
export function parseIgnored(text) {
  return text
    .split("\0")
    .filter(Boolean)
    .filter(entry => !entry.startsWith(".git/"))
    .map(entry =>
      entry.endsWith("/")
        ? {
            file: entry.slice(0, -1),
            isDirectory: true
          }
        : {
            file: entry,
            isDirectory: false
          }
    );
}

/** `text` with every spelling of `from` (an absolute path) replaced by `to`, so output names the real files. Pure. */
export function rewritePaths({ text, from, to }) {
  const spellings = [
    [from, to],
    [from.replaceAll("\\", "/"), to.replaceAll("\\", "/")],
    [from.replaceAll("/", "\\"), to.replaceAll("/", "\\")]
  ];
  let result = text;
  for (const [source, target] of spellings) {
    result = result.replaceAll(source, target);
  }

  return result;
}

/** The directory of a slot: one per repository and slot number, outside the repository so no tool walks into it. Pure. */
export function slotDirectory({ base, repoKey, slot }) {
  return path.join(base, repoKey, `slot-${slot}`);
}
