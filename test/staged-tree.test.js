import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import {
  existsSync,
  lstatSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  statSync,
  utimesSync,
  writeFileSync
} from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";

import { snapshotStaged, touchedFiles, writeBackFixes } from "lint-config/avi12-lint/staged/fixes";
import { parseIgnored, parseIndex, rewritePaths } from "lint-config/avi12-lint/staged/sync";
import { materializeStagedTree } from "lint-config/avi12-lint/staged/tree";

const SHA_A = "a".repeat(40);
const SHA_B = "b".repeat(40);
const FILE_MODE = "100644";
const LATER_MS = 5000;

function gitIn({ root, args }) {
  return execFileSync("git", args, {
    cwd: root,
    encoding: "utf8"
  });
}

function write({ root, file, text }) {
  mkdirSync(path.dirname(path.join(root, file)), { recursive: true });
  writeFileSync(path.join(root, file), text);
}

/** A repository with a commit, a staged file, an unstaged edit, an untracked file and an ignored folder. */
function makeRepo() {
  const scratch = mkdtempSync(path.join(tmpdir(), "avi12-lint-staged-test-"));
  const root = path.join(scratch, "repo");
  mkdirSync(root);
  gitIn({
    root,
    args: ["init", "-q", "-b", "main"]
  });
  gitIn({
    root,
    args: ["config", "user.email", "test@example.com"]
  });
  gitIn({
    root,
    args: ["config", "user.name", "test"]
  });
  gitIn({
    root,
    args: ["config", "core.autocrlf", "false"]
  });
  write({
    root,
    file: ".gitignore",
    text: "dist/\n"
  });
  write({
    root,
    file: "src/kept.ts",
    text: "export const kept = 1;\n"
  });
  gitIn({
    root,
    args: ["add", "."]
  });
  gitIn({
    root,
    args: ["commit", "-q", "-m", "init"]
  });
  write({
    root,
    file: "src/staged.ts",
    text: "export const staged = 1;\n"
  });
  gitIn({
    root,
    args: ["add", "src/staged.ts"]
  });
  write({
    root,
    file: "src/kept.ts",
    text: "half written (\n"
  });
  write({
    root,
    file: "src/untracked.ts",
    text: "also half written (\n"
  });
  write({
    root,
    file: "dist/out.js",
    text: "built\n"
  });
  return {
    root,
    env: {
      AVI12_LINT_STAGED_DIR: path.join(scratch, "trees")
    },
    cleanup: () =>
      rmSync(scratch, {
        recursive: true,
        force: true
      })
  };
}

test("parseIndex keeps stage 0 entries, drops submodules and reports conflicts", () => {
  const text = [
    `${FILE_MODE} ${SHA_A} 0\tsrc/a.ts`,
    `160000 ${SHA_B} 0\tvendor/sub`,
    `${FILE_MODE} ${SHA_A} 1\tsrc/c.ts`,
    `${FILE_MODE} ${SHA_B} 2\tsrc/c.ts`
  ].join("\0");
  const { entries, conflicts } = parseIndex(`${text}\0`);
  assert.deepEqual([...entries.keys()], ["src/a.ts"]);
  assert.deepEqual(conflicts, ["src/c.ts"]);
});

test("parseIgnored marks folders and never links .git", () => {
  assert.deepEqual(parseIgnored("node_modules/\0.git/x\0last.log\0"), [
    {
      file: "node_modules",
      isDirectory: true
    },
    {
      file: "last.log",
      isDirectory: false
    }
  ]);
});

test("rewritePaths names the real files in either slash style", () => {
  const text = rewritePaths({
    text: "C:\\t\\tree\\src\\a.ts:1 and C:/t/tree/src/b.ts:2",
    from: "C:\\t\\tree",
    to: "C:\\repo"
  });
  assert.equal(text, "C:\\repo\\src\\a.ts:1 and C:/repo/src/b.ts:2");
});

test("the staged tree holds the index, links ignored folders and leaves out unstaged and untracked edits", () => {
  const { root, env, cleanup } = makeRepo();
  try {
    const first = materializeStagedTree({
      root,
      env
    });
    const { tree } = first;
    assert.equal(readFileSync(path.join(tree, "src/kept.ts"), "utf8"), "export const kept = 1;\n");
    assert.ok(existsSync(path.join(tree, "src/staged.ts")));
    assert.ok(!existsSync(path.join(tree, "src/untracked.ts")));
    assert.ok(lstatSync(path.join(tree, "dist")).isSymbolicLink());
    assert.equal(readFileSync(path.join(tree, "dist/out.js"), "utf8"), "built\n");
    const keptTime = statSync(path.join(tree, "src/kept.ts")).mtimeMs;
    first.release();

    write({
      root,
      file: "src/staged.ts",
      text: "export const staged = 2;\n"
    });
    gitIn({
      root,
      args: ["add", "src/staged.ts"]
    });
    gitIn({
      root,
      args: ["rm", "-q", "--cached", ".gitignore"]
    });
    const second = materializeStagedTree({
      root,
      env
    });
    assert.equal(second.tree, tree);
    assert.equal(statSync(path.join(tree, "src/kept.ts")).mtimeMs, keptTime);
    assert.equal(readFileSync(path.join(tree, "src/staged.ts"), "utf8"), "export const staged = 2;\n");
    assert.ok(!existsSync(path.join(tree, ".gitignore")));
    assert.ok(existsSync(path.join(root, "dist/out.js")), "removing links never touches what they point at");
    second.release();
  } finally {
    cleanup();
  }
});

test("a busy slot makes a second run take the next one", () => {
  const { root, env, cleanup } = makeRepo();
  try {
    const first = materializeStagedTree({
      root,
      env
    });
    const second = materializeStagedTree({
      root,
      env
    });
    assert.notEqual(first.tree, second.tree);
    first.release();
    second.release();
  } finally {
    cleanup();
  }
});

function fixInTree({ tree, file, text }) {
  const target = path.join(tree, file);
  writeFileSync(target, text);
  const later = new Date(Date.now() + LATER_MS);
  utimesSync(target, later, later);
}

test("a fix in the staged tree reaches the index and the working tree; one that overlaps unstaged edits is refused", () => {
  const { root, env, cleanup } = makeRepo();
  try {
    write({
      root,
      file: "src/partial.ts",
      text: "one\ntwo\nthree\nfour\nfive\n"
    });
    write({
      root,
      file: "src/clash.ts",
      text: "alpha\n"
    });
    gitIn({
      root,
      args: ["add", "src/partial.ts", "src/clash.ts"]
    });
    write({
      root,
      file: "src/partial.ts",
      text: "one\ntwo\nthree\nfour\nFIVE\n"
    });
    write({
      root,
      file: "src/clash.ts",
      text: "unstaged alpha\n"
    });
    const staged = materializeStagedTree({
      root,
      env
    });
    const files = ["src/staged.ts", "src/partial.ts", "src/clash.ts"];
    const snapshot = snapshotStaged({
      tree: staged.tree,
      files
    });
    fixInTree({
      tree: staged.tree,
      file: "src/staged.ts",
      text: "export const staged = 1\n"
    });
    fixInTree({
      tree: staged.tree,
      file: "src/partial.ts",
      text: "ONE\ntwo\nthree\nfour\nfive\n"
    });
    fixInTree({
      tree: staged.tree,
      file: "src/clash.ts",
      text: "fixed alpha\n"
    });
    const { applied, conflicts } = writeBackFixes({
      root,
      tree: staged.tree,
      entries: staged.entries,
      snapshot
    });
    staged.release();
    assert.deepEqual(applied, ["src/staged.ts", "src/partial.ts"]);
    assert.deepEqual(conflicts, ["src/clash.ts"]);
    assert.equal(
      gitIn({
        root,
        args: ["show", ":src/staged.ts"]
      }),
      "export const staged = 1\n"
    );
    assert.equal(readFileSync(path.join(root, "src/staged.ts"), "utf8"), "export const staged = 1\n");
    assert.equal(
      gitIn({
        root,
        args: ["show", ":src/partial.ts"]
      }),
      "ONE\ntwo\nthree\nfour\nfive\n"
    );
    assert.equal(readFileSync(path.join(root, "src/partial.ts"), "utf8"), "ONE\ntwo\nthree\nfour\nFIVE\n");
    assert.equal(
      gitIn({
        root,
        args: ["show", ":src/clash.ts"]
      }),
      "alpha\n"
    );
    assert.equal(readFileSync(path.join(root, "src/clash.ts"), "utf8"), "unstaged alpha\n");
  } finally {
    cleanup();
  }
});

test("touchedFiles lists the staged files whose time or size changed", () => {
  const snapshot = new Map([
    [
      "a",
      {
        mtimeMs: 1,
        size: 1
      }
    ],
    [
      "b",
      {
        mtimeMs: 1,
        size: 1
      }
    ]
  ]);
  assert.deepEqual(
    touchedFiles({
      snapshot,
      stat: file =>
        file === "a"
          ? {
              mtimeMs: 2,
              size: 1
            }
          : {
              mtimeMs: 1,
              size: 1
            }
    }),
    ["a"]
  );
});
