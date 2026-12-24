import assert from "node:assert/strict";
import { test } from "node:test";

import {
  DETEKT_CHUNK_FILES,
  DETEKT_CONCURRENCY,
  javaCommand,
  KOTLIN_JVM_FLAGS,
  kotlinNotices,
  kotlinSteps,
  MINIMUM_JAVA_VERSION,
  parseJavaMajor,
  TYPE_BOUND_RULES
} from "lint-config/avi12-lint/kotlin";
import { formatReport } from "lint-config/avi12-lint/kotlin-report";
import { ensureTool, toolPath } from "lint-config/avi12-lint/kotlin-tools";
import { plan } from "lint-config/avi12-lint/plan";

const PRESET = "node_modules/lint-config/packages/kotlin-config";
const TOOLS = {
  ktlint: "cache/ktlint.jar",
  detekt: "cache/detekt.jar"
};
const BASE = {
  java: "java",
  tools: TOOLS,
  presetDirectory: PRESET,
  projectFiles: ["app/Main.kt", "ui/View.kt", "build/Out.kt", "docs/README.md"],
  platform: "linux"
};

function steps(overrides = {}) {
  return kotlinSteps({
    ...BASE,
    ...overrides
  });
}

test("java versions are read from both the old and the new scheme", () => {
  assert.equal(parseJavaMajor('java version "24.0.2" 2025-07-15'), 24);
  assert.equal(parseJavaMajor('openjdk version "17.0.9" 2023-10-17'), 17);
  assert.equal(parseJavaMajor('java version "1.8.0_392"'), 8);
  assert.equal(parseJavaMajor("command not found"), undefined);
});

test("the java command follows JAVA_HOME", () => {
  assert.equal(javaCommand({}), "java");
  assert.equal(javaCommand({ JAVA_HOME: "C:\\jdk\\" }), "C:\\jdk/bin/java");
});

test("a missing or old java is reported clearly, and a failed download names its cause", () => {
  assert.match(kotlinNotices({ javaMajor: undefined })[0], /Java 17 or newer \(none was found/);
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

test("a full run gives ktlint the preset editorconfig and the repo's Kotlin files minus ignored folders, serially", () => {
  const [ktlint, detekt] = steps();
  assert.equal(ktlint.name, "ktlint");
  assert.equal(detekt.name, "detekt");
  assert.deepEqual(
    [ktlint, detekt].map(step => step.isParallel),
    [false, false]
  );
  assert.ok(ktlint.isDirect && detekt.isDirect);
  assert.deepEqual(ktlint.command.slice(0, 1 + KOTLIN_JVM_FLAGS.length), ["java", ...KOTLIN_JVM_FLAGS]);
  assert.ok(ktlint.command.includes(`--editorconfig=${PRESET}/.editorconfig`));
  assert.deepEqual(ktlint.split.files, ["app/Main.kt", "ui/View.kt"]);
  assert.equal(detekt.argumentFile.text, "--input\napp/Main.kt,ui/View.kt\n");
  assert.equal(detekt.command.at(-1), `@${detekt.argumentFile.path}`);
  assert.ok(!ktlint.command.includes("--format"));
});

test("detekt is layered preset then consumer, never autocorrects, and keeps its heap small", () => {
  const [, detekt] = steps({ consumerDetekt: "config/detekt/detekt.yml" });
  const { command } = detekt;
  assert.ok(KOTLIN_JVM_FLAGS.includes("-Xmx768m") && command.includes("-Xmx768m"));
  assert.equal(command[command.indexOf("--config") + 1], `${PRESET}/detekt.yml,config/detekt/detekt.yml`);
  assert.ok(command.includes("--parallel") && command.includes("--build-upon-default-config"));
  assert.ok(!command.includes("--auto-correct") && !command.includes("-ac"));
  assert.equal(command[command.indexOf("--classpath") + 1], TOOLS.detekt);
});

test("fix mode formats with ktlint and still checks with detekt", () => {
  const [ktlint, detekt] = steps({ isFix: true });
  assert.ok(ktlint.command.includes("--format"));
  assert.ok(!detekt.command.includes("--format"));
});

test("changed files narrow both steps, drop ignored folders, and skip when no Kotlin file changed", () => {
  const [ktlint, detekt] = steps({
    changedFiles: ["app/src/Main.kt", "build/Generated.kt", "script.kts", "README.md", "generated/Api.kt"]
  });
  assert.deepEqual(ktlint.split.files, ["app/src/Main.kt", "script.kts"]);
  assert.equal(detekt.argumentFile.text, "--input\napp/src/Main.kt,app/Main.kt,ui/View.kt\n");
  assert.deepEqual(steps({ changedFiles: ["README.md", "build/X.kt"] }), []);
  assert.deepEqual(steps({ projectFiles: ["generated/Api.kt", ".gradle/X.kt"] }), []);
});

test("a change of Kotlin scripts alone runs ktlint only", () => {
  const [ktlint, ...others] = steps({ changedFiles: ["build.gradle.kts", "settings.gradle.kts"] });
  assert.equal(ktlint.name, "ktlint");
  assert.deepEqual(others, []);
});

test("detekt reads every source once one changed, so a call into an unchanged file still resolves", () => {
  const [, detekt] = steps({ changedFiles: ["app/Main.kt"] });
  assert.equal(detekt.argumentFile.text, "--input\napp/Main.kt,ui/View.kt\n");
});

const MANY = Array.from({ length: 1000 }, (_, index) => `app/src/main/kotlin/Feature${index}.kt`);

test("a small project is one detekt run with every rule", () => {
  const [, detekt] = steps({ changedFiles: ["app/Main.kt"] });
  assert.equal(detekt.commands, undefined);
  assert.equal(detekt.rules, undefined);
});

test("a large project splits detekt into chunks of at most DETEKT_CHUNK_FILES, two at once, without the type-bound rules", () => {
  const [, chunks, ...rest] = steps({
    projectFiles: MANY,
    changedFiles: undefined
  });
  assert.equal(chunks.name, "detekt");
  assert.equal(chunks.concurrency, DETEKT_CONCURRENCY);
  assert.equal(chunks.commands.length, 3);
  assert.deepEqual(chunks.rules, {
    mode: "except",
    names: TYPE_BOUND_RULES
  });
  const input = chunks.argumentFiles.flatMap(({ text }) => text.split("\n")[1].split(","));
  assert.deepEqual(input, MANY);
  assert.ok(chunks.argumentFiles.every(({ text }) => text.split("\n")[1].split(",").length <= DETEKT_CHUNK_FILES));
  assert.equal(rest.length, 1);
});

test("the type-bound rules run once over every source, on a full run only", () => {
  const [, , types] = steps({
    projectFiles: MANY,
    changedFiles: undefined
  });
  assert.equal(types.name, "detekt-types");
  assert.deepEqual(types.rules, {
    mode: "only",
    names: TYPE_BOUND_RULES
  });
  assert.equal(types.argumentFile.text, `--input\n${MANY.join(",")}\n`);
  assert.equal(types.commands, undefined);
  assert.equal(
    steps({
      projectFiles: MANY,
      changedFiles: MANY.slice(0, 5)
    }).length,
    2
  );
  assert.equal(
    steps({
      projectFiles: MANY,
      changedFiles: MANY.slice(0, 5),
      isFull: true
    }).length,
    3
  );
});

test("an incremental run chunks only the changed files", () => {
  const changed = MANY.slice(0, 5);
  const [, chunks] = steps({
    projectFiles: MANY,
    changedFiles: changed
  });
  assert.equal(chunks.commands.length, 1);
  assert.equal(chunks.argumentFiles[0].text, `--input\n${changed.join(",")}\n`);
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
    ["text-check", "ktlint", "detekt"]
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

test("type resolution can be turned off, which drops the classpath", () => {
  const [, detekt] = steps({ isTypeResolved: false });
  assert.ok(!detekt.command.includes("--classpath"));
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

test("every Kotlin step carries the environment the runner reads", () => {
  for (const step of steps({ projectFiles: MANY })) {
    assert.deepEqual(step.env, {});
  }
});
