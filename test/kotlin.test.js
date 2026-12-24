import assert from "node:assert/strict";
import path from "node:path";
import { test } from "node:test";

import {
  javaCommand,
  KOTLIN_INPUT_FILE,
  kotlinBinary,
  kotlinNotices,
  kotlinSteps,
  MINIMUM_JAVA_VERSION,
  NATIVE_KTLINT_RULES,
  parseJavaMajor
} from "lint-config/avi12-lint/kotlin";
import { fixKotlinFiles, fixKotlinText } from "lint-config/avi12-lint/kotlin-fix";
import { formatReport } from "lint-config/avi12-lint/kotlin-report";
import { ensureTool, toolPath } from "lint-config/avi12-lint/kotlin-tools";
import { plan } from "lint-config/avi12-lint/plan";

const PRESET = "node_modules/lint-config/packages/kotlin-config";
const BASE = {
  binary: "bin/kotlin-lint",
  presetDirectory: PRESET,
  projectFiles: ["app/Main.kt", "ui/View.kt", "build/Out.kt", "docs/README.md"]
};
const FALLBACK = {
  java: "java",
  ktlint: "cache/ktlint.jar"
};

function steps(overrides = {}) {
  return kotlinSteps({
    ...BASE,
    ...overrides
  });
}

test("java versions are read from both the old and the new scheme", () => {
  assert.equal(parseJavaMajor('java version "24.0.2" 2025-07-15'), 24);
  assert.equal(parseJavaMajor('java version "1.8.0_392"'), 8);
  assert.equal(parseJavaMajor("command not found"), undefined);
});

test("the java command follows JAVA_HOME", () => {
  assert.equal(javaCommand({}), "java");
  assert.equal(javaCommand({ JAVA_HOME: "C:\\jdk\\" }), "C:\\jdk/bin/java");
});

test("notices say what is skipped: the crate, the build, the optional JVM fallback", () => {
  assert.match(kotlinNotices({ isBinaryMissing: true })[0], /crate was not found/);
  assert.match(kotlinNotices({ buildError: "no cargo" })[0], /could not be built \(no cargo\)/);
  assert.match(kotlinNotices({ javaMajor: undefined })[0], /not yet native.*none was found/);
  assert.match(kotlinNotices({ javaMajor: 11 })[0], /Java 11 was found/);
  assert.deepEqual(kotlinNotices({ javaMajor: MINIMUM_JAVA_VERSION }), []);
  assert.match(
    kotlinNotices({
      javaMajor: 21,
      toolError: "offline"
    })[0],
    /could not be prepared \(offline\)/
  );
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

test("the ktlint jar is one optional fallback for the rules that are not native, and never formats", () => {
  const [native, ktlint, ...others] = steps(FALLBACK);
  assert.equal(native.name, "kotlin-lint");
  assert.deepEqual(others, []);
  assert.equal(ktlint.name, "ktlint");
  assert.equal(ktlint.reporter, "ktlint");
  assert.deepEqual(ktlint.rules, {
    mode: "except",
    names: NATIVE_KTLINT_RULES
  });
  assert.deepEqual(ktlint.split.files, ["app/Main.kt", "ui/View.kt"]);
  assert.ok(ktlint.command.includes(`--editorconfig=${PRESET}/.editorconfig`));
  assert.ok(!ktlint.command.includes("--format"));
  assert.ok(!steps(FALLBACK).some(step => step.name.startsWith("detekt")));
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
  assert.deepEqual(
    names({
      languages: ["kotlin"],
      kotlin: {
        ...BASE,
        ...FALLBACK
      }
    }),
    ["text-check", "kotlin-lint", "ktlint"]
  );
});

test("the native report keeps either format's rule under its tool, and counts them", () => {
  const report = formatReport({
    tool: "native",
    text: "A.kt:1:1: Unused import (standard:no-unused-imports)\nA.kt:2:3: Magic number. [MagicNumber]\n"
  });
  assert.equal(
    report,
    "A.kt:1:1  ktlint/no-unused-imports  Unused import\nA.kt:2:3  detekt/MagicNumber  Magic number.\navi12-lint: kotlin-lint: 2 findings\n"
  );
});

test("a report keeps only, or drops, the findings of the listed rules", () => {
  const text = "A.kt:1:1: one [UnsafeCast]\nB.kt:2:2: two [MagicNumber]\nAnalysis failed with 2 weighted issues.\n";
  const only = formatReport({
    tool: "detekt",
    text,
    rules: {
      mode: "only",
      names: ["UnsafeCast"]
    }
  });
  const except = formatReport({
    tool: "detekt",
    text,
    rules: {
      mode: "except",
      names: ["UnsafeCast"]
    }
  });
  assert.match(only, /UnsafeCast/);
  assert.doesNotMatch(only, /MagicNumber/);
  assert.match(except, /MagicNumber/);
  assert.doesNotMatch(except, /UnsafeCast/);
  assert.equal(
    formatReport({
      tool: "detekt",
      text: "A.kt:1:1: one [UnsafeCast]\n",
      rules: {
        mode: "except",
        names: ["UnsafeCast"]
      }
    }),
    ""
  );
});

test("the report reads both tools into one shape, drops the noise and keeps a crash", () => {
  const ktlint = formatReport({
    tool: "ktlint",
    text: [
      "WARNING: A restricted method has been called",
      "src/A.kt:3:1: Wildcard import (standard:no-wildcard-imports)",
      "",
      "Summary error count (descending) by rule:",
      "  standard:no-wildcard-imports: 1"
    ].join("\n")
  });
  assert.equal(ktlint, "src/A.kt:3:1  ktlint/no-wildcard-imports  Wildcard import\navi12-lint: ktlint: 1 finding\n");
  const detekt = formatReport({
    tool: "detekt",
    text: "C:\\repo\\A.kt:2:35: This expression contains a magic number. [MagicNumber]\nAnalysis failed with 1 weighted issues.\n"
  });
  assert.equal(
    detekt,
    "C:\\repo\\A.kt:2:35  detekt/MagicNumber  This expression contains a magic number.\navi12-lint: detekt: 1 finding\n"
  );
  assert.equal(
    formatReport({
      tool: "detekt",
      text: "WARNING: x\n"
    }),
    ""
  );
  assert.match(
    formatReport({
      tool: "detekt",
      text: "Provided configuration file is invalid\n"
    }),
    /invalid/
  );
});

function fakeSystem({ cached, downloaded }) {
  const calls = [];
  const files = new Map(cached === undefined ? [] : [["cache/tool.jar", cached]]);
  return {
    calls,
    dependencies: {
      async hashFile(file) {
        calls.push(`hash ${file}`);
        const hash = files.get(file);
        if (hash === undefined) {
          throw new Error("missing");
        }

        return hash;
      },
      async download({ file }) {
        calls.push("download");
        files.set(file, downloaded);
      },
      async makeDirectory() {},
      async move(from, to) {
        calls.push(`move ${from} ${to}`);
        files.set(to, files.get(from));
        files.delete(from);
      },
      async remove(file) {
        calls.push(`remove ${file}`);
        files.delete(file);
      }
    }
  };
}

const TOOL = {
  file: "tool.jar",
  url: "https://example.invalid/tool.jar",
  sha256: "good"
};

test("a cached jar with the pinned hash is used without a download", async () => {
  const { calls, dependencies } = fakeSystem({ cached: "good" });
  const found = await ensureTool({
    tool: TOOL,
    cacheDirectory: "cache",
    dependencies
  });
  assert.equal(
    found,
    toolPath({
      cacheDirectory: "cache",
      tool: TOOL
    })
  );
  assert.ok(!calls.includes("download"));
});

test("a missing or corrupt jar is downloaded, verified and moved into place", async () => {
  for (const cached of [undefined, "corrupt"]) {
    const { calls, dependencies } = fakeSystem({
      cached,
      downloaded: "good"
    });
    await ensureTool({
      tool: TOOL,
      cacheDirectory: "cache",
      dependencies
    });
    assert.ok(calls.includes("download"));
    assert.ok(calls.includes("move cache/tool.jar.part cache/tool.jar"));
  }
});

test("a download that does not match the pinned hash is deleted and rejected", async () => {
  const { calls, dependencies } = fakeSystem({ downloaded: "evil" });
  await assert.rejects(
    ensureTool({
      tool: TOOL,
      cacheDirectory: "cache",
      dependencies
    }),
    /expected good/
  );
  assert.ok(calls.includes("remove cache/tool.jar.part"));
  assert.ok(!calls.some(call => call.startsWith("move")));
});

test("a path under the working directory is written relative to it", () => {
  const text = "C:\\repo\\app\\A.kt:2:35: bad [MagicNumber]\nD:\\other\\B.kt:1:1: bad [MagicNumber]\n";
  const report = formatReport({
    tool: "detekt",
    text,
    cwd: "C:\\repo"
  });
  assert.ok(report.startsWith("app/A.kt:2:35  detekt/MagicNumber"));
  assert.ok(report.includes("D:\\other\\B.kt:1:1"));
});
