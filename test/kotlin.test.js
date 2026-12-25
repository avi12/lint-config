import assert from "node:assert/strict";
import path from "node:path";
import { test } from "node:test";

import { KOTLIN_INPUT_FILE, kotlinBinary, kotlinNotices, kotlinSteps } from "lint-config/avi12-lint/kotlin";
import { fixKotlinFiles, fixKotlinText } from "lint-config/avi12-lint/kotlin-fix";
import { formatReport } from "lint-config/avi12-lint/kotlin-report";
import { plan } from "lint-config/avi12-lint/plan";

const PRESET = "node_modules/lint-config/packages/kotlin-config";
const BASE = {
  binary: "bin/kotlin-lint",
  presetDirectory: PRESET,
  projectFiles: ["app/Main.kt", "ui/View.kt", "build/Out.kt", "docs/README.md"]
};
function steps(overrides = {}) {
  return kotlinSteps({
    ...BASE,
    ...overrides
  });
}

test("notices say what is skipped: the crate or the build", () => {
  assert.match(kotlinNotices({ isBinaryMissing: true })[0], /crate was not found/);
  assert.match(kotlinNotices({ buildError: "no cargo" })[0], /could not be built \(no cargo\)/);
  assert.match(
    kotlinNotices({
      buildError: "error: x",
      isBlocked: true
    })[0],
    /did not build \(error: x\), so the Kotlin checks failed/
  );
  assert.deepEqual(kotlinNotices({}), []);
});

test("the binary is found built, or its crate is named for a build, or nothing", () => {
  const crates = ["a/crate", "b/crate"];
  const built = path.join("b/crate", "target", "release", "kotlin-lint.exe");
  const manifests = crates.map(crate => path.join(crate, "Cargo.toml"));
  assert.deepEqual(
    kotlinBinary({
      crateDirectories: crates,
      hasFile: file => [...manifests, built].includes(file),
      platform: "win32"
    }),
    { binary: built }
  );
  assert.deepEqual(
    kotlinBinary({
      crateDirectories: crates,
      hasFile: file => manifests.includes(file),
      platform: "linux"
    }),
    { buildCrate: "a/crate" }
  );
  assert.deepEqual(
    kotlinBinary({
      crateDirectories: crates,
      hasFile: () => false,
      platform: "linux"
    }),
    {}
  );
});

test("one native process gets the preset, the consumer detekt config and every Kotlin file", () => {
  const [native, ...others] = steps({ consumerDetekt: "config/detekt.yml" });
  assert.deepEqual(others, []);
  assert.equal(native.name, "kotlin-lint");
  assert.deepEqual(native.command, [
    "bin/kotlin-lint",
    "--config-dir",
    PRESET,
    "--detekt-config",
    "config/detekt.yml",
    `@${KOTLIN_INPUT_FILE}`
  ]);
  assert.equal(native.argumentFile.text, "app/Main.kt\nui/View.kt\n");
  assert.ok(native.isDirect && native.isGuarded && !native.isParallel);
  assert.equal(native.commands, undefined);
  assert.equal(native.concurrency, undefined);
});

test("a large project is still one process, with no chunks", () => {
  const many = Array.from({ length: 1500 }, (_, index) => `src/F${index}.kt`);
  const result = steps({ projectFiles: many });
  assert.equal(result.length, 1);
  assert.equal(result[0].argumentFile.text.split("\n").length, 1501);
});

test("changed files narrow the step, drop ignored folders, and skip when no Kotlin file changed", () => {
  const [native] = steps({ changedFiles: ["app/src/Main.kt", "build/Generated.kt", "build.gradle.kts", "README.md"] });
  assert.equal(native.argumentFile.text, "app/src/Main.kt\nbuild.gradle.kts\n");
  assert.deepEqual(steps({ changedFiles: ["README.md", "build/X.kt"] }), []);
});

test("fixes cover trailing spaces, blank-line runs and the final newline, and spare raw strings", () => {
  assert.equal(fixKotlinText("val a = 1  \n\n\n\nval b = 2"), "val a = 1\n\nval b = 2\n");
  assert.equal(fixKotlinText("val a = 1\r\n\r\n\r\nval b = 2\r\n\r\n"), "val a = 1\r\n\r\nval b = 2\r\n");
  assert.equal(fixKotlinText('val s = """\n  keep  \n\n\n  me\n"""\n'), 'val s = """\n  keep  \n\n\n  me\n"""\n');
  assert.equal(fixKotlinText(""), "");
  const written = {};
  const changed = fixKotlinFiles({
    files: ["a.kt", "b.kt"],
    read: file => (file === "a.kt" ? "x \n" : "y\n"),
    write(file, text) {
      written[file] = text;
    }
  });
  assert.deepEqual(changed, ["a.kt"]);
  assert.deepEqual(written, { "a.kt": "x\n" });
});

test("plan adds the Kotlin steps only when the runner prepared them", () => {
  function names(given) {
    return plan({
      hasFile: () => false,
      ...given
    }).map(step => step.name);
  }
  assert.deepEqual(names({ languages: ["kotlin"] }), ["text-check"]);
  assert.deepEqual(
    names({
      languages: ["kotlin"],
      kotlin: BASE
    }),
    ["text-check", "kotlin-lint"]
  );
});

test("the native report keeps either format's rule under its tool, and counts them", () => {
  const report = formatReport({
    text: "A.kt:1:1: Unused import (standard:no-unused-imports)\nA.kt:2:3: Magic number. [MagicNumber]\n"
  });
  assert.equal(
    report,
    "A.kt:1:1  ktlint/no-unused-imports  Unused import\nA.kt:2:3  detekt/MagicNumber  Magic number.\navi12-lint: kotlin-lint: 2 findings\n"
  );
});

test("the report drops blank lines and keeps a crash", () => {
  assert.equal(formatReport({ text: "\n" }), "");
  assert.match(formatReport({ text: "Provided configuration file is invalid\n" }), /invalid/);
});

test("a path under the working directory is written relative to it", () => {
  const text = "C:\\repo\\app\\A.kt:2:35: bad [MagicNumber]\nD:\\other\\B.kt:1:1: bad [MagicNumber]\n";
  const report = formatReport({
    text,
    cwd: "C:\\repo"
  });
  assert.ok(report.startsWith("app/A.kt:2:35  detekt/MagicNumber"));
  assert.ok(report.includes("D:\\other\\B.kt:1:1"));
});
