import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { test } from "node:test";

import { kotlinBinary } from "lint-config/avi12-lint/kotlin";

const PRESET = resolve("packages/kotlin-config");
const FIXTURES = join(PRESET, "fixtures");
const { binary } = kotlinBinary({
  crateDirectories: [resolve("crates/kotlin-lint")],
  hasFile: existsSync,
  platform: process.platform
});
const skip = binary ? false : "kotlin-lint is not built (cargo build --release)";

function kotlinFiles(directory) {
  return readdirSync(directory)
    .filter(name => name.endsWith(".kt"))
    .map(name => join(directory, name));
}

/** `File.kt:rule` of every finding over the fixtures of `folder` and the must-not-flag ones. */
function found(folder) {
  const files = [...kotlinFiles(join(FIXTURES, folder)), ...kotlinFiles(join(FIXTURES, "ok"))];
  const { stdout } = spawnSync(binary, ["--config-dir", PRESET, ...files], { encoding: "utf8" });
  return stdout
    .split(/\r?\n/)
    .map(line => /^(.+?):\d+:\d+: .*(?:\[(\w+)\]|\(standard:([\w-]+)\))$/.exec(line))
    .filter(Boolean)
    .map(([, file, detekt, ktlint]) => `${file.split(/[\\/]/).pop()}:${detekt ?? ktlint}`);
}

function isClean(entries) {
  return !entries.some(entry => entry.startsWith("AllClear.kt"));
}

test("each detekt rule flags its must-flag file and nothing flags the must-not-flag file", { skip }, () => {
  const entries = found("detekt-flag");
  for (const file of kotlinFiles(join(FIXTURES, "detekt-flag"))) {
    const name = file.split(/[\\/]/).pop();
    const rule = name.replace(/\.kt$/, "");
    assert.ok(entries.includes(`${name}:${rule}`), `${rule} did not flag ${name}`);
  }

  assert.ok(isClean(entries));
});

test("each ktlint rule flags its must-flag file and nothing flags the must-not-flag file", { skip }, () => {
  const entries = found("ktlint-flag");
  const expected = {
    "NoWildcardImports.kt": "no-wildcard-imports",
    "ImportOrdering.kt": "import-ordering",
    "NoUnusedImports.kt": "no-unused-imports",
    "Indent.kt": "indent",
    "Filename.kt": "filename"
  };
  for (const [name, rule] of Object.entries(expected)) {
    assert.ok(entries.includes(`${name}:${rule}`), `${rule} did not flag ${name}`);
  }

  assert.ok(isClean(entries));
});
