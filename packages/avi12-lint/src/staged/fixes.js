import { copyFileSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

import { git, gitBytes } from "./git.js";
import { statOfTreeFile } from "./tree.js";

/** The `{ mtimeMs, size }` of each staged file in the tree, taken before the fixers run. */
export function snapshotStaged({ tree, files }) {
  return new Map(files.map(file => [file, statOfTreeFile(path.join(tree, file))]));
}

/** The staged files a fixer touched in the tree since `snapshot`. Pure but for the stat it is given. */
export function touchedFiles({ snapshot, stat }) {
  return [...snapshot]
    .filter(([file, before]) => {
      const after = stat(file);
      return after && (after.mtimeMs !== before?.mtimeMs || after.size !== before?.size);
    })
    .map(([file]) => file);
}

/**
 * Merges the fix (`baseSha` to `fixedPath`) into the working tree file, which holds unstaged edits; false when the two
 * overlap or the file is gone, and then the working file is left as it was.
 */
function mergeIntoWorkingFile({ root, file, baseSha, fixedPath }) {
  const scratch = mkdtempSync(path.join(tmpdir(), "avi12-lint-merge-"));
  try {
    const basePath = path.join(scratch, "base");
    writeFileSync(
      basePath,
      git({
        root,
        args: ["cat-file", "--filters", `--path=${file}`, baseSha]
      })
    );
    const merged = gitBytes({
      root,
      args: ["merge-file", "-p", "-q", file, basePath, fixedPath]
    });
    writeFileSync(path.join(root, file), merged);
    return true;
  } catch {
    return false;
  } finally {
    rmSync(scratch, {
      recursive: true,
      force: true
    });
  }
}

function workingShaOf({ root, file }) {
  try {
    return git({
      root,
      args: ["hash-object", `--path=${file}`, "--", file]
    }).trim();
  } catch {
    return undefined;
  }
}

/**
 * Carries the fixes made in the staged tree back to the repository at `root`: each staged file a fixer changed gets
 * the fixed blob in the index and the same change in the working tree, so the commit holds the fix and the unstaged
 * diff stays as it was. A file without unstaged edits is copied; a file with some gets the fix merged into them, and when
 * the two overlap nothing of it changes and its name is returned in `conflicts`. Returns `{ applied, conflicts }`.
 */
export function writeBackFixes({ root, tree, entries, snapshot }) {
  const applied = [];
  const conflicts = [];
  const changed = touchedFiles({
    snapshot,
    stat: file => statOfTreeFile(path.join(tree, file))
  });
  for (const file of changed) {
    const { mode, sha: baseSha } = entries.get(file);
    const fixedPath = path.join(tree, file);
    const fixedSha = git({
      root,
      args: ["hash-object", "-w", `--path=${file}`, "--", fixedPath]
    }).trim();
    if (fixedSha === baseSha) {
      continue;
    }

    const workingSha = workingShaOf({
      root,
      file
    });
    const isFullyStaged = workingSha === baseSha;
    if (isFullyStaged) {
      copyFileSync(fixedPath, path.join(root, file));
    } else if (
      !workingSha ||
      !mergeIntoWorkingFile({
        root,
        file,
        baseSha,
        fixedPath
      })
    ) {
      conflicts.push(file);
      continue;
    }

    git({
      root,
      args: ["update-index", "--cacheinfo", `${mode},${fixedSha},${file}`]
    });
    entries.set(file, {
      mode,
      sha: fixedSha
    });
    applied.push(file);
  }

  return {
    applied,
    conflicts
  };
}
