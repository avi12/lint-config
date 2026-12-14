import { createHash } from "node:crypto";
import {
  copyFileSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";

import { git } from "./git.js";
import { parseIgnored, parseIndex, slotDirectory } from "./sync.js";

const SLOT_COUNT = 4;
const LINKS_FILE = "links.json";
const TREE_INDEX_FILE = "index";
const LOCK_DIRECTORY = "lock";
const OWNER_FILE = "owner";
const TREE_DIRECTORY = "tree";
const FILE_LIST = "files.txt";
/** An ignored file bigger than this is left out of the tree: generated sources are small, archives are not. */
const MAX_COPIED_BYTES = 8 * 1024 * 1024;
const REPO_KEY_LENGTH = 12;
const SHOWN_CONFLICTS = 3;
/** How long a lock with no owner yet counts as held: the run that made it is writing its process id. */
const LOCK_GRACE_MS = 10_000;
const NOT_FOUND = "ENOENT";

/** Where the staged trees live: `AVI12_LINT_STAGED_DIR`, else the system temporary folder. */
function baseDirectory(env) {
  return env["AVI12_LINT_STAGED_DIR"] ?? path.join(tmpdir(), "avi12-lint-staged");
}

function isAlive(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return error.code === "EPERM";
  }
}

/** Takes the slot's lock (a folder, created atomically), or takes it over when the process that held it is gone. */
function tryLock(directory) {
  const lock = path.join(directory, LOCK_DIRECTORY);
  mkdirSync(directory, { recursive: true });
  try {
    mkdirSync(lock);
  } catch {
    const ownerFile = path.join(lock, OWNER_FILE);
    const owner = Number(existsSync(ownerFile) ? readFileSync(ownerFile, "utf8") : 0);
    const isStarting = owner === 0 && Date.now() - (statOf(lock)?.mtimeMs ?? 0) < LOCK_GRACE_MS;
    const isHeld = isStarting || (owner > 0 && isAlive(owner));
    if (isHeld) {
      return false;
    }
  }

  writeFileSync(path.join(lock, OWNER_FILE), String(process.pid));
  return true;
}

function release(directory) {
  rmSync(path.join(directory, LOCK_DIRECTORY), {
    recursive: true,
    force: true
  });
}

function statOf(file) {
  try {
    const { mtimeMs, size } = lstatSync(file);
    return {
      mtimeMs,
      size
    };
  } catch {
    return undefined;
  }
}

/** Removes a link alone, never what it points at. */
function removeLink(file) {
  try {
    const isLink = lstatSync(file).isSymbolicLink();
    rmSync(file, {
      recursive: !isLink,
      force: true
    });
  } catch (error) {
    if (error.code !== NOT_FOUND) {
      throw error;
    }
  }
}

function readLinks(directory) {
  const file = path.join(directory, LINKS_FILE);
  return existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : [];
}

function linkIgnored({ root, tree, ignored }) {
  for (const { file, isDirectory } of ignored) {
    const source = path.join(root, file);
    const target = path.join(tree, file);
    mkdirSync(path.dirname(target), { recursive: true });

    if (isDirectory) {
      if (!existsSync(target)) {
        symlinkSync(source, target, "junction");
      }

      continue;
    }

    const size = statOf(source)?.size ?? Infinity;
    const isStale = size <= MAX_COPIED_BYTES && statOf(target)?.size !== size;
    if (isStale) {
      copyFileSync(source, target);
    }
  }
}

/**
 * Brings the slot's tree to the index. The tree has a private index of its own (Git's object store is shared, the
 * repository's index is never written), so `read-tree --reset -u` rewrites only the files whose blob changed or that a
 * tool touched, removes the ones that left, and keeps every other file and its time, as `git reset --hard` would.
 */
function sync({ root, directory }) {
  const tree = path.join(directory, TREE_DIRECTORY);
  const { entries, conflicts } = parseIndex(
    git({
      root,
      args: ["ls-files", "--stage", "-z"]
    })
  );
  if (conflicts.length > 0) {
    throw new Error(`the index has unmerged paths (${conflicts.slice(0, SHOWN_CONFLICTS).join(", ")})`);
  }

  const indexTree = git({
    root,
    args: ["write-tree"]
  }).trim();
  const ignored = parseIgnored(
    git({
      root,
      args: ["ls-files", "--others", "--ignored", "--exclude-standard", "--directory", "-z"]
    })
  ).filter(({ file }) => !entries.has(file));
  const links = ignored.map(({ file }) => file);
  const isLinked = new Set(links);
  for (const link of readLinks(directory)) {
    if (!isLinked.has(link)) {
      removeLink(path.join(tree, link));
    }
  }

  rmSync(path.join(directory, LINKS_FILE), { force: true });
  mkdirSync(tree, { recursive: true });
  git({
    root,
    args: ["read-tree", "--reset", "-u", indexTree],
    env: {
      GIT_INDEX_FILE: path.join(directory, TREE_INDEX_FILE),
      GIT_WORK_TREE: tree
    }
  });
  linkIgnored({
    root,
    tree,
    ignored
  });
  writeFileSync(path.join(directory, LINKS_FILE), JSON.stringify(links));
  return {
    tree,
    entries
  };
}

/**
 * Materializes the index of the repository at `root` into a tree outside it: what is staged, with the unstaged edits
 * and untracked files of other people left out, and the ignored paths (dependencies, build output) linked in. A tree
 * is kept per repository in one of a few slots, each locked by one run, and synced incrementally, so unchanged files
 * keep their times and a second run writes only what changed. Returns `{ tree, directory, entries, fileList, release }`;
 * `release` frees the slot. Throws when every slot is busy, the index has conflicts or Git fails.
 */
export function materializeStagedTree({ root, env = process.env }) {
  const repoKey = createHash("sha1").update(path.resolve(root).toLowerCase()).digest("hex").slice(0, REPO_KEY_LENGTH);
  const slot = [...Array(SLOT_COUNT).keys()]
    .map(index =>
      slotDirectory({
        base: baseDirectory(env),
        repoKey,
        slot: index
      })
    )
    .find(tryLock);
  if (!slot) {
    throw new Error(`all ${SLOT_COUNT} staged trees are in use`);
  }

  try {
    const { tree, entries } = sync({
      root,
      directory: slot
    });
    const fileList = path.join(slot, FILE_LIST);
    writeFileSync(fileList, [...entries.keys()].join("\n"));
    return {
      tree,
      directory: slot,
      entries,
      fileList,
      release() {
        release(slot);
      }
    };
  } catch (error) {
    release(slot);
    throw error;
  }
}

export { statOf as statOfTreeFile };
