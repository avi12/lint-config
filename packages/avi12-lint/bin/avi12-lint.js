#!/usr/bin/env node
import { spawn, spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { argumentBudget, batchCommands, runPooled } from "#src/batch.js";
import { changedFiles, mergeBase, removedStagedFiles, stagedFiles } from "#src/changed-files.js";
import { CPP_LOCAL_FILE, CPP_PRESET_DIRECTORY, planCppConfig, staleCppFiles } from "#src/cpp-config.js";
import { runCppTidy } from "#src/cpp-tidy.js";
import { cppDependencies, locateLlvmTools, visualStudioEnvironment } from "#src/cpp-tools.js";
import { cppNotices, cppScope } from "#src/cpp.js";
import {
  CSHARP_LOCAL_FILE,
  CSHARP_PRESET_DIRECTORY,
  csharpPreset,
  planCsharpConfig,
  staleCsharpFiles
} from "#src/csharp-config.js";
import { csharpExemptions, csharpNotices, csharpTargets, parseDotnetMajor } from "#src/csharp.js";
import { mergeFallowConfig } from "#src/fallow-config.js";
import {
  guardLimits,
  killCommands,
  parseProcessTable,
  POLL_INTERVAL_MS,
  processTableCommand,
  treeUsage,
  watchdog
} from "#src/guard.js";
import { fixKotlinFiles } from "#src/kotlin-fix.js";
import { formatReport } from "#src/kotlin-report.js";
import { ensureTool } from "#src/kotlin-tools.js";
import {
  javaCommand,
  KOTLIN_CACHE_DIRECTORY,
  KOTLIN_CRATE_DIRECTORY,
  KOTLIN_PRESET_DIRECTORY,
  kotlinBinary,
  kotlinFiles,
  kotlinNotices,
  parseJavaMajor
} from "#src/kotlin.js";
import { detectLanguages, isIgnoredPath } from "#src/languages.js";
import { hasBinary, pathWithLocalBins } from "#src/local-bins.js";
import { languageNotices, plan } from "#src/plan.js";
import {
  cargoRoots,
  planRustConfig,
  RUST_LOCAL_FILE,
  RUST_PRESET_DIRECTORY,
  staleRustFiles
} from "#src/rust-config.js";
import { probeRustTools, rustNotices } from "#src/rust.js";
import { affectsLanguage, toolFiles } from "#src/scope.js";
import { snapshotStaged, writeBackFixes } from "#src/staged/fixes.js";
import { rewritePaths } from "#src/staged/sync.js";
import { materializeStagedTree } from "#src/staged/tree.js";
import { findingsOf, isTextChecked, parseExemptions, withoutExempted } from "#src/text-check.js";

const args = process.argv.slice(2);

const FALLOW_PRESET = "lint-config/fallow";
const FALLOW_LOCAL = "fallow.local.json";
const FALLOW_OUTPUT = ".fallowrc.json";

function writeFallowConfig() {
  const presetPath = createRequire(path.join(process.cwd(), "package.json")).resolve(FALLOW_PRESET);
  const base = JSON.parse(readFileSync(presetPath, "utf8"));
  const local = existsSync(FALLOW_LOCAL) ? JSON.parse(readFileSync(FALLOW_LOCAL, "utf8")) : {};
  const { $schema: schema, ...merged } = mergeFallowConfig({
    base,
    local
  });
  writeFileSync(
    FALLOW_OUTPUT,
    `${JSON.stringify(
      {
        $schema: schema,
        ...merged
      },
      null,
      2
    )}
`
  );
  console.log(`avi12-lint: wrote ${FALLOW_OUTPUT} from ${FALLOW_PRESET} and ${FALLOW_LOCAL}`);
}

const CONFIG_FILE = "avi12-lint.config.json";
/** The repository the run started in: Git is asked there even after the run moves into a staged tree. */
const REPO_ROOT = process.cwd();
/** Set by a staged run for the tools it starts in the staged tree, which is no Git repository: the index's files. */
const FILE_LIST_VARIABLE = "AVI12_LINT_FILE_LIST";

function listProjectFiles() {
  const fileList = process.env[FILE_LIST_VARIABLE];
  if (fileList) {
    return readFileSync(fileList, "utf8").split("\n").filter(Boolean);
  }

  const { stdout } = spawnSync("git", ["ls-files", "--cached", "--others", "--exclude-standard"], {
    cwd: REPO_ROOT,
    encoding: "utf8"
  });
  return stdout.split("\n").filter(Boolean);
}

function runTextCheck(requested) {
  const config = existsSync(CONFIG_FILE) ? JSON.parse(readFileSync(CONFIG_FILE, "utf8")) : {};
  const exemptions = parseExemptions(config);
  const files = (requested.length > 0 ? requested : listProjectFiles()).filter(isTextChecked);
  const findings = files
    .filter(file => existsSync(file))
    .flatMap(file =>
      findingsOf({
        file,
        text: readFileSync(file, "utf8")
      })
    );
  const reported = withoutExempted({
    findings,
    exemptions
  });
  for (const { file, line, rule, message } of reported) {
    console.log(`${file}:${line}: ${rule}: ${message}`);
  }

  return reported.length === 0 ? 0 : 1;
}

if (args[0] === "fallow-config") {
  writeFallowConfig();
  process.exit(0);
}

if (args[0] === "text-check") {
  process.exit(runTextCheck(args.slice(1)));
}

const RUST_PRESET_FILES = {
  lints: "lints.toml",
  clippy: "clippy.toml",
  rustfmt: "rustfmt.toml",
  deny: "deny.toml"
};

function writeGeneratedFile({ file, text, isCrlfRepo = false }) {
  const isCrlf = isCrlfRepo || (existsSync(file) && readFileSync(file, "utf8").includes("\r\n"));
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, isCrlf ? text.replaceAll("\n", "\r\n") : text);
}

function readRustText(file) {
  return readFileSync(file, "utf8").replaceAll("\r\n", "\n");
}

function rustPresetFile(file) {
  const directory = process.env["AVI12_LINT_RUST_PRESET"] ?? path.join(process.cwd(), RUST_PRESET_DIRECTORY);
  return path.join(directory, file);
}

function readRustPlan() {
  const preset = Object.fromEntries(
    Object.entries(RUST_PRESET_FILES).map(([name, file]) => [name, readRustText(rustPresetFile(file))])
  );
  const manifests = listProjectFiles()
    .filter(file => path.basename(file) === "Cargo.toml" && !isIgnoredPath(file))
    .map(file => ({
      path: file,
      text: readRustText(file)
    }));
  const locals = new Map();
  for (const root of cargoRoots(manifests)) {
    const localPath = root.directory === "." ? RUST_LOCAL_FILE : `${root.directory}/${RUST_LOCAL_FILE}`;
    if (existsSync(localPath)) {
      locals.set(root.directory, readRustText(localPath));
    }
  }

  const { files, problems } = planRustConfig({
    preset,
    manifests,
    locals
  });
  const existing = new Map([...files.keys()].map(file => [file, existsSync(file) ? readRustText(file) : undefined]));
  return {
    files,
    problems,
    stale: staleRustFiles({
      files,
      existing
    })
  };
}

function runRustConfig() {
  const { files, problems, stale } = readRustPlan();
  const isCheck = args.includes("--check");
  for (const problem of problems) {
    console.log(`avi12-lint: ${problem}`);
  }

  if (isCheck) {
    for (const file of stale) {
      console.log(`avi12-lint: ${file} differs from lint-config rust-config; run avi12-lint rust-config`);
    }

    const isOutOfDate = stale.length > 0 || problems.length > 0;
    return isOutOfDate ? 1 : 0;
  }

  for (const file of stale) {
    writeGeneratedFile({
      file,
      text: files.get(file)
    });
    console.log(`avi12-lint: wrote ${file}`);
  }

  const hasProblems = problems.length > 0;
  return hasProblems ? 1 : 0;
}

if (args[0] === "rust-config") {
  process.exit(runRustConfig());
}

function readCppText(file) {
  return readFileSync(file, "utf8").replaceAll("\r\n", "\n");
}

/** A repo with no root package.json has no root node_modules, so the preset comes from the running package. */
const RUNNING_CPP_PRESET = fileURLToPath(new URL("../../cpp-config", import.meta.url));

function cppPresetFile(file) {
  const installed = path.join(process.cwd(), CPP_PRESET_DIRECTORY);
  const directory = process.env["AVI12_LINT_CPP_PRESET"] ?? (existsSync(installed) ? installed : RUNNING_CPP_PRESET);
  return path.join(directory, file);
}

function readCppLocal() {
  return existsSync(CPP_LOCAL_FILE) ? JSON.parse(readCppText(CPP_LOCAL_FILE)) : {};
}

function readCppPlan() {
  const { files, problems } = planCppConfig({
    preset: {
      format: JSON.parse(readCppText(cppPresetFile("format.json"))),
      tidy: JSON.parse(readCppText(cppPresetFile("tidy.json")))
    },
    local: readCppLocal()
  });
  const existing = new Map([...files.keys()].map(file => [file, existsSync(file) ? readCppText(file) : undefined]));
  return {
    files,
    problems,
    stale: staleCppFiles({
      files,
      existing
    })
  };
}

function runCppConfig() {
  const { files, problems, stale } = readCppPlan();
  for (const problem of problems) {
    console.log(`avi12-lint: ${problem}`);
  }

  if (args.includes("--check")) {
    for (const file of stale) {
      console.log(`avi12-lint: ${file} differs from lint-config cpp-config; run avi12-lint cpp-config`);
    }

    const isOutOfDate = stale.length > 0 || problems.length > 0;
    return isOutOfDate ? 1 : 0;
  }

  for (const file of stale) {
    writeGeneratedFile({
      file,
      text: files.get(file)
    });
    console.log(`avi12-lint: wrote ${file}`);
  }

  const hasProblems = problems.length > 0;
  return hasProblems ? 1 : 0;
}

if (args[0] === "cpp-config") {
  process.exit(runCppConfig());
}

function readCsharpText(file) {
  return readFileSync(file, "utf8").replaceAll("\r\n", "\n");
}

function csharpPresetFile(file) {
  const directory = process.env["AVI12_LINT_CSHARP_PRESET"] ?? path.join(process.cwd(), CSHARP_PRESET_DIRECTORY);
  return path.join(directory, file);
}

function readCsharpLocal() {
  return existsSync(CSHARP_LOCAL_FILE) ? JSON.parse(readCsharpText(CSHARP_LOCAL_FILE)) : {};
}

function readCsharpPreset() {
  return csharpPreset(file => JSON.parse(readCsharpText(csharpPresetFile(file))));
}

function readCsharpPlan() {
  const existingProps = "Directory.Build.props";
  const { files, problems } = planCsharpConfig({
    preset: readCsharpPreset(),
    local: readCsharpLocal(),
    existing: new Map(existsSync(existingProps) ? [[existingProps, readCsharpText(existingProps)]] : [])
  });
  const existing = new Map([...files.keys()].map(file => [file, existsSync(file) ? readCsharpText(file) : undefined]));
  return {
    files,
    problems,
    stale: staleCsharpFiles({
      files,
      existing
    })
  };
}

function runCsharpConfig() {
  const { files, problems, stale } = readCsharpPlan();
  for (const problem of problems) {
    console.log(`avi12-lint: ${problem}`);
  }

  if (args.includes("--check")) {
    for (const file of stale) {
      console.log(`avi12-lint: ${file} differs from lint-config csharp-config; run avi12-lint csharp-config`);
    }

    const isOutOfDate = stale.length > 0 || problems.length > 0;
    return isOutOfDate ? 1 : 0;
  }

  const isCrlfRepo = /^end_of_line = crlf$/m.test(files.get(".editorconfig"));
  for (const file of stale) {
    writeGeneratedFile({
      file,
      text: files.get(file),
      isCrlfRepo
    });
    console.log(`avi12-lint: wrote ${file}`);
  }

  const hasProblems = problems.length > 0;
  return hasProblems ? 1 : 0;
}

if (args[0] === "csharp-config") {
  process.exit(runCsharpConfig());
}

const isStaged = args.includes("--staged");
const isChanged = args.includes("--changed");
let files;
if (isStaged) {
  files = stagedFiles();
} else if (isChanged) {
  files = changedFiles();
}

const removedFiles = isStaged ? removedStagedFiles() : [];

const SVELTE_GLOB = "*.svelte";
const VUE_GLOB = "*.vue";

function repoHas(glob) {
  const { stdout, status } = spawnSync("git", ["ls-files", "--cached", "--others", "--exclude-standard", "--", glob], {
    cwd: REPO_ROOT,
    encoding: "utf8"
  });
  return status === 0 ? stdout.trim() !== "" : true;
}

function repoHasMarker(pathspec) {
  const { stdout, status } = spawnSync(
    "git",
    ["ls-files", "--cached", "--others", "--exclude-standard", "--", `:(glob)**/${pathspec}`],
    {
      cwd: REPO_ROOT,
      encoding: "utf8"
    }
  );
  return status === 0 && stdout.trim() !== "";
}

const OXFMT_PRESET = "lint-config/oxfmt";

function presetIgnores() {
  try {
    const resolved = createRequire(path.join(process.cwd(), "package.json")).resolve(OXFMT_PRESET);
    return JSON.parse(readFileSync(resolved, "utf8")).ignorePatterns ?? [];
  } catch {
    return [];
  }
}

const languages = detectLanguages(repoHasMarker);
const hasSvelte = repoHas(SVELTE_GLOB);
const hasVue = repoHas(VUE_GLOB);

/**
 * A staged run checks the index, not the working tree: it is materialized into a tree outside the repository and every
 * step runs there, so another person's unstaged edit or untracked file can never fail this commit.
 */
function enterStagedTree() {
  const isWanted = isStaged && process.env["AVI12_LINT_STAGED_TREE"] !== "0" && files.length + removedFiles.length > 0;
  if (!isWanted) {
    return undefined;
  }

  try {
    const prefix = spawnSync("git", ["rev-parse", "--show-prefix"], {
      encoding: "utf8"
    }).stdout.trim();
    if (prefix !== "") {
      throw new Error("avi12-lint runs from a subfolder of the repository");
    }

    const staged = materializeStagedTree({ root: REPO_ROOT });
    process.env[FILE_LIST_VARIABLE] = staged.fileList;
    process.chdir(staged.tree);
    return {
      ...staged,
      snapshot: snapshotStaged({
        tree: staged.tree,
        files
      })
    };
  } catch (error) {
    const reason = error instanceof Error ? error.message.split("\n")[0] : String(error);
    console.log(
      `avi12-lint: could not build the staged tree (${reason}), so the working tree is checked; unstaged and untracked files can fail this run`
    );
    return undefined;
  }
}

const stagedTree = enterStagedTree();

/** Whether a language's checks can say something new, so its tools are probed and fetched only then. */
function isAffected(language) {
  return (
    languages.includes(language) &&
    affectsLanguage({
      language,
      changedFiles: files,
      removedFiles
    })
  );
}

const IS_KOTLIN_REQUIRED = process.env["AVI12_LINT_REQUIRE_KOTLIN"] === "1";
const KOTLIN_TOOLS_FILE = `${KOTLIN_PRESET_DIRECTORY}/tools.json`;
const DETEKT_CONFIG_NAME = "detekt.yml";

function findConsumerDetekt() {
  const [shallowest] = listProjectFiles()
    .filter(file => path.basename(file) === DETEKT_CONFIG_NAME && !file.includes("node_modules/"))
    .sort((left, right) => left.split("/").length - right.split("/").length);
  return shallowest ? path.resolve(shallowest) : undefined;
}

const OWN_KOTLIN_CRATE = fileURLToPath(new URL("../../../crates/kotlin-lint", import.meta.url));

/** The native linter's binary, built with cargo only when it is missing; `{ error }` says why there is none. */
function prepareKotlinBinary() {
  const located = kotlinBinary({
    crateDirectories: [path.resolve(KOTLIN_CRATE_DIRECTORY), OWN_KOTLIN_CRATE],
    hasFile: existsSync,
    platform: process.platform
  });
  if (located.binary) {
    return located;
  }

  if (!located.buildCrate) {
    return { isMissing: true };
  }

  const build = spawnSync(
    "cargo",
    ["build", "--release", "--quiet", "--manifest-path", path.join(located.buildCrate, "Cargo.toml")],
    { encoding: "utf8" }
  );
  if (build.error || build.status !== 0) {
    return { error: build.error?.message ?? build.stderr.trim().split("\n").at(-1) ?? "cargo failed" };
  }

  return kotlinBinary({
    crateDirectories: [located.buildCrate],
    hasFile: existsSync,
    platform: process.platform
  });
}

/** The optional ktlint fallback for the rules that are not native yet: `{ java, ktlint }` or the notices saying why not. */
async function prepareKtlintFallback() {
  const java = javaCommand(process.env);
  const probe = spawnSync(java, ["-version"], { encoding: "utf8" });
  const javaMajor = probe.error ? undefined : parseJavaMajor(`${probe.stderr}${probe.stdout}`);
  const javaNotices = kotlinNotices({ javaMajor });
  if (javaNotices.length > 0) {
    return { notices: javaNotices };
  }

  try {
    const { ktlint } = JSON.parse(readFileSync(KOTLIN_TOOLS_FILE, "utf8"));
    const jar = await ensureTool({
      tool: ktlint,
      cacheDirectory: KOTLIN_CACHE_DIRECTORY
    });
    return {
      notices: [],
      java,
      ktlint: path.resolve(jar)
    };
  } catch (error) {
    return {
      notices: kotlinNotices({
        javaMajor,
        toolError: error instanceof Error ? error.message : String(error)
      })
    };
  }
}

async function prepareKotlin() {
  const isPresetInstalled = existsSync(KOTLIN_TOOLS_FILE);
  if (!isPresetInstalled) {
    return {
      notices: ["avi12-lint: lint-config kotlin-config is not installed, so the Kotlin checks were skipped"]
    };
  }

  const native = prepareKotlinBinary();
  if (!native.binary) {
    return {
      notices: kotlinNotices({
        isBinaryMissing: native.isMissing,
        buildError: native.error
      })
    };
  }

  const fallback = process.env["AVI12_LINT_KOTLIN_JVM"] === "0" ? { notices: [] } : await prepareKtlintFallback();
  return {
    notices: fallback.notices,
    kotlin: {
      binary: path.resolve(native.binary),
      java: fallback.java,
      ktlint: fallback.ktlint,
      presetDirectory: path.resolve(KOTLIN_PRESET_DIRECTORY),
      consumerDetekt: findConsumerDetekt(),
      projectFiles: listProjectFiles()
    }
  };
}

const kotlinPreparation = isAffected("kotlin") ? await prepareKotlin() : { notices: [] };

const IS_RUST_REQUIRED = process.env["AVI12_LINT_REQUIRE_RUST"] === "1";
function isRunnable(probeArguments) {
  const probe = spawnSync("cargo", probeArguments, { encoding: "utf8" });
  return !probe.error && probe.status === 0;
}

function prepareRust() {
  const { hasCargo, tools } = probeRustTools(isRunnable);
  const isPresetInstalled = existsSync(rustPresetFile("lints.toml"));
  const configPlan = isPresetInstalled
    ? readRustPlan()
    : {
        stale: [],
        problems: []
      };
  const manifests = listProjectFiles()
    .filter(file => path.basename(file) === "Cargo.toml" && !isIgnoredPath(file))
    .map(file => ({
      path: file,
      text: readRustText(file)
    }));
  return {
    notices: rustNotices({
      hasCargo,
      tools,
      isPresetInstalled,
      staleFiles: configPlan.stale,
      problems: configPlan.problems
    }),
    isBlocked: configPlan.stale.length > 0 || configPlan.problems.length > 0,
    rust: hasCargo
      ? {
          roots: cargoRoots(manifests),
          tools,
          env: process.env,
          cwd: process.cwd().replaceAll("\\", "/")
        }
      : undefined
  };
}

const rustPreparation = isAffected("rust") ? prepareRust() : { notices: [] };

const IS_CPP_REQUIRED = process.env["AVI12_LINT_REQUIRE_CPP"] === "1";

function prepareCpp() {
  const tools = locateLlvmTools(process.env);
  const isPresetInstalled = existsSync(cppPresetFile("tidy.json"));
  const configPlan = isPresetInstalled
    ? readCppPlan()
    : {
        stale: [],
        problems: []
      };
  const local = readCppLocal();
  const projectFiles = listProjectFiles().filter(file => existsSync(file));
  const hasSources =
    cppScope({
      files: projectFiles,
      local
    }).files.length > 0;
  return {
    notices: cppNotices({
      tools,
      isPresetInstalled,
      staleFiles: configPlan.stale,
      problems: configPlan.problems,
      hasDatabaseSource: Boolean(local.database) || !tools.tidy
    }),
    isBlocked: configPlan.stale.length > 0 || configPlan.problems.length > 0,
    cpp: hasSources
      ? {
          files: projectFiles,
          local,
          tools,
          env: process.env,
          cwd: process.cwd().replaceAll("\\", "/")
        }
      : undefined
  };
}

const cppPreparation = isAffected("cpp") ? prepareCpp() : { notices: [] };

const IS_CSHARP_REQUIRED = process.env["AVI12_LINT_REQUIRE_CSHARP"] === "1";

function prepareCsharp() {
  const probe = spawnSync("dotnet", ["--version"], { encoding: "utf8" });
  const dotnetMajor = probe.error || probe.status !== 0 ? undefined : parseDotnetMajor(probe.stdout);
  const isPresetInstalled = existsSync(csharpPresetFile("diagnostics.json"));
  const configPlan = isPresetInstalled
    ? readCsharpPlan()
    : {
        stale: [],
        problems: []
      };
  const local = readCsharpLocal();
  const notices = csharpNotices({
    dotnetMajor,
    isPresetInstalled,
    staleFiles: configPlan.stale,
    problems: configPlan.problems
  });
  const targets = csharpTargets({
    files: listProjectFiles().filter(file => existsSync(file)),
    local
  });
  return {
    notices,
    isBlocked: configPlan.stale.length > 0 || configPlan.problems.length > 0,
    csharp:
      targets.length > 0
        ? {
            targets,
            tools: {
              dotnet: dotnetMajor !== undefined
            },
            formatExcludes: isPresetInstalled ? Object.keys(readCsharpPreset().formatExcludes) : [],
            env: process.env,
            cwd: process.cwd().replaceAll("\\", "/")
          }
        : undefined
  };
}

const csharpPreparation = isAffected("csharp") ? prepareCsharp() : { notices: [] };
const isKotlinFix = args.includes("--fix") && Boolean(kotlinPreparation.kotlin);
if (isKotlinFix) {
  const fixed = fixKotlinFiles({
    files: kotlinFiles(
      toolFiles({
        tool: "kotlin",
        changedFiles: files
      }) ?? listProjectFiles()
    ).filter(existsSync),
    read: file => readFileSync(file, "utf8"),
    write: (file, text) => writeFileSync(file, text)
  });
  if (fixed.length > 0) {
    console.log(`avi12-lint: kotlin: fixed trailing spaces, blank lines and final newline in ${fixed.join(", ")}`);
  }
}

const steps = plan({
  hasFile: existsSync,
  hasSvelte,
  hasVue,
  isFix: args.includes("--fix"),
  changedFiles: files,
  removedFiles,
  isStaged,
  fallowBase: isChanged && !isStaged ? mergeBase() : undefined,
  isFallowFull: args.includes("--full") || process.env["AVI12_LINT_FALLOW_FULL"] === "1",
  isNestedConfigAllowed: process.env["AVI12_LINT_NESTED_CONFIG"] === "1" || args.includes("--nested-config"),
  oxfmtIgnores: presetIgnores(),
  languages,
  astGrepExemptions: languages.includes("csharp") ? csharpExemptions(readCsharpLocal()) : undefined,
  kotlin: kotlinPreparation.kotlin,
  rust: rustPreparation.rust,
  cpp: cppPreparation.cpp,
  csharp: csharpPreparation.csharp,
  platform: process.platform
});

for (const notice of languageNotices({
  hasFile: existsSync,
  languages
})) {
  console.log(notice);
}

for (const notice of [
  ...kotlinPreparation.notices,
  ...rustPreparation.notices,
  ...cppPreparation.notices,
  ...csharpPreparation.notices
]) {
  console.log(notice);
}

const isFallowSkipped =
  isStaged &&
  hasBinary({
    hasFile: existsSync,
    file: "node_modules/.bin/fallow"
  });
if (isFallowSkipped) {
  console.log(
    "avi12-lint: fallow skipped with --staged (it audits commits against a base, not the index); use --changed or pnpm lint"
  );
}

const NODE_OPTIONS = "NODE_OPTIONS";

function resolveEnv({ key, value }) {
  const isNodeOptions = key === NODE_OPTIONS;
  if (isNodeOptions) {
    return [process.env[NODE_OPTIONS], value].filter(Boolean).join(" ");
  }

  return path.resolve(value);
}

function readUsage(pid) {
  const { command, args: tableArgs, unit } = processTableCommand(process.platform);
  const { stdout, status } = spawnSync(command, tableArgs, { encoding: "utf8" });
  if (status !== 0) {
    return undefined;
  }

  const usage = treeUsage({
    rows: parseProcessTable({
      text: stdout,
      unit
    }),
    pid
  });
  return usage.megabytes > 0 ? usage : undefined;
}

function terminate({ pid, usage }) {
  const commands = killCommands({
    platform: process.platform,
    pids: usage?.pids ?? [pid],
    pid
  });
  for (const [command, commandArgs] of commands) {
    spawnSync(command, commandArgs);
  }
}

function run({ name, command, env, rawEnv, limits, isFirst, isGuarded, isDirect, reporter, rules }) {
  return new Promise(resolve => {
    const [program, ...programArguments] = command;
    const child = spawn(program, programArguments, {
      shell: !isDirect,
      env: {
        ...process.env,
        ...pathWithLocalBins({
          cwd: process.cwd(),
          env: process.env
        }),
        ...Object.fromEntries(
          Object.entries(env).map(([key, value]) => [
            key,
            resolveEnv({
              key,
              value
            })
          ])
        ),
        ...rawEnv
      }
    });
    const chunks = [];
    let isDone = false;
    let failure;
    if (isGuarded) {
      watchdog({
        ...(limits ?? guardLimits(process.env)),
        readUsage: () => readUsage(child.pid),
        terminate: usage =>
          terminate({
            pid: child.pid,
            usage
          }),
        isDone: () => isDone,
        intervalMs: POLL_INTERVAL_MS,
        now: Date.now,
        wait: milliseconds => new Promise(done => setTimeout(done, milliseconds))
      }).then(message => {
        failure = message;
      });
    }

    child.stdout.on("data", chunk => chunks.push(chunk));
    child.stderr.on("data", chunk => chunks.push(chunk));
    child.on("close", status => {
      isDone = true;

      if (isFirst) {
        console.log(`avi12-lint: ${name}`);
      }

      const output = Buffer.concat(chunks);
      const text = reporter
        ? formatReport({
            tool: reporter,
            text: output.toString(),
            cwd: process.cwd(),
            rules
          })
        : output.toString();
      process.stdout.write(
        stagedTree
          ? rewritePaths({
              text,
              from: stagedTree.tree,
              to: REPO_ROOT
            })
          : text
      );

      if (failure) {
        console.log(failure);
      }

      // detekt exits 2 when it found something; a run that keeps only some rules is clean if none of those was found
      const isOtherRulesOnly = Boolean(rules) && status === 2 && text === "";
      const isSuccess = (status === 0 || isOtherRulesOnly) && !failure;
      resolve(isSuccess ? 0 : 1);
    });
  });
}

const USAGE_TTL_MS = 700;
let usageReadAt = 0;
let usageMegabytes = 0;

function memoizedUsage() {
  const isStale = Date.now() - usageReadAt > USAGE_TTL_MS;
  if (isStale) {
    usageMegabytes = readUsage(process.pid)?.megabytes ?? 0;
    usageReadAt = Date.now();
  }

  return usageMegabytes;
}

async function runTidy(step) {
  console.log("avi12-lint: clang-tidy");
  const code = await runCppTidy({
    tidy: step.tidy,
    deps: cppDependencies({
      toolEnv: visualStudioEnvironment(process.env),
      usageMegabytes: memoizedUsage,
      log: text => console.log(text)
    })
  });
  return code;
}

function runStep(step) {
  if (step.tidy) {
    return runTidy(step);
  }

  const { name, command, env, rawEnv, limits, split, isGuarded, isDirect, reporter, rules, concurrency } = step;
  for (const argumentFile of [...(step.argumentFile ? [step.argumentFile] : []), ...(step.argumentFiles ?? [])]) {
    mkdirSync(path.dirname(argumentFile.path), { recursive: true });
    writeFileSync(argumentFile.path, argumentFile.text);
  }

  const commands =
    step.commands ??
    (split
      ? batchCommands({
          ...split,
          budget: argumentBudget({
            platform: process.platform,
            env: process.env
          })
        })
      : [command]);
  return runPooled({
    commands,
    limit: concurrency ?? 1,
    runOne: ({ command: batch, isFirst }) =>
      run({
        name,
        command: batch,
        env,
        rawEnv,
        limits,
        isFirst,
        isGuarded,
        isDirect,
        reporter,
        rules
      })
  });
}

const ONLY_PREFIX = "--only=";
const onlyFamily = args.find(argument => argument.startsWith(ONLY_PREFIX))?.slice(ONLY_PREFIX.length);
const selected = onlyFamily ? steps.filter(({ family }) => family === onlyFamily) : steps;
const parallel = selected.filter(({ isParallel }) => isParallel);
const serial = selected.filter(({ isParallel }) => !isParallel);
const results = await Promise.all(parallel.map(runStep));
for (const step of serial) {
  results.push(await runStep(step));
}
/** Carries the fixes made in the staged tree to the index and the working tree; a fix that overlaps unstaged edits fails. */
function finishStagedTree() {
  if (!stagedTree) {
    return 0;
  }

  process.chdir(REPO_ROOT);
  const { applied, conflicts } = args.includes("--fix")
    ? writeBackFixes({
        root: REPO_ROOT,
        tree: stagedTree.tree,
        entries: stagedTree.entries,
        snapshot: stagedTree.snapshot
      })
    : {
        applied: [],
        conflicts: []
      };
  stagedTree.release();

  if (applied.length > 0) {
    console.log(`avi12-lint: fixed and staged ${applied.join(", ")}`);
  }

  for (const file of conflicts) {
    console.log(`avi12-lint: ${file}: the fix overlaps your unstaged edits, so it was not applied; fix it by hand`);
  }

  return conflicts.length > 0 ? 1 : 0;
}

results.push(finishStagedTree());
const isKotlinSkipped = IS_KOTLIN_REQUIRED && kotlinPreparation.notices.length > 0;
const isRustBlocked = IS_RUST_REQUIRED && rustPreparation.notices.length > 0;
const isCppBlocked = IS_CPP_REQUIRED && cppPreparation.notices.length > 0;
const isCsharpBlocked = IS_CSHARP_REQUIRED && csharpPreparation.notices.length > 0;
const isFailed =
  results.includes(1) ||
  isKotlinSkipped ||
  isRustBlocked ||
  Boolean(rustPreparation.isBlocked) ||
  isCppBlocked ||
  Boolean(cppPreparation.isBlocked) ||
  isCsharpBlocked ||
  Boolean(csharpPreparation.isBlocked);
process.exit(isFailed ? 1 : 0);
