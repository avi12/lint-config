import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const BIN = fileURLToPath(new URL("../packages/avi12-lint/bin/avi12-lint.js", import.meta.url));

test("cpp-config works in a repo with no root node_modules", () => {
  const directory = mkdtempSync(path.join(tmpdir(), "avi12-cpp-preset-"));
  const { status, stderr } = spawnSync(process.execPath, [BIN, "cpp-config"], {
    cwd: directory,
    encoding: "utf8"
  });
  assert.equal(status, 0, stderr);
  assert.equal(existsSync(path.join(directory, ".clang-format")), true);
  rmSync(directory, {
    recursive: true,
    force: true
  });
});
