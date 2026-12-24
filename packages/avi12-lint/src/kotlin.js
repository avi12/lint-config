import path from "node:path";

import { isIgnoredPath, LANGUAGE_PATTERNS } from "./languages.js";

/** The preset package a consumer installs; `avi12-lint` reads its `.editorconfig`, `detekt.yml` and `tools.json`. */
export const KOTLIN_PRESET_DIRECTORY = "node_modules/lint-config/packages/kotlin-config";

/** Where the optional ktlint jar and the native linter's input list are cached, under the repo's own `.verify` folder. */
export const KOTLIN_CACHE_DIRECTORY = ".verify/kotlin-tools";

/** Where the native linter's input list is written: one path per line, read through its `@file` syntax. */
export const KOTLIN_INPUT_FILE = `${KOTLIN_CACHE_DIRECTORY}/kotlin-lint-input.txt`;

/** The crate of the native linter, inside an installed `lint-config`. */
export const KOTLIN_CRATE_DIRECTORY = "node_modules/lint-config/crates/kotlin-lint";

/** The Java release ktlint 1.8 needs, for the optional fallback only. */
export const MINIMUM_JAVA_VERSION = 17;

/**
 * The ktlint rules the native linter checks. The optional ktlint jar runs every other rule, so a rule the native
 * linter does not port yet still reports, and a new ktlint rule is covered by default.
 */
export const NATIVE_KTLINT_RULES = [
  "class-naming",
  "filename",
  "final-newline",
  "function-naming",
  "import-ordering",
  "max-line-length",
  "no-blank-line-before-rbrace",
  "no-consecutive-blank-lines",
  "no-empty-first-line-in-class-body",
  "no-empty-first-line-in-method-block",
  "no-multi-spaces",
  "no-semi",
  "no-trailing-spaces",
  "no-unused-imports",
  "no-wildcard-imports",
  "package-name",
  "property-naming"
];

/** Kotlin scripts (`build.gradle.kts`) are linted like sources by the native linter and by ktlint. */
export function kotlinFiles(candidates) {
  return candidates.filter(file => LANGUAGE_PATTERNS.kotlin.test(file) && !isIgnoredPath(file));
}

/**
 * Reads the Java major version from the text `java -version` prints (`version "24.0.2"` or the old `"1.8.0_392"`);
 * undefined when the text holds no version. Pure.
 */
export function parseJavaMajor(text) {
  const match = /version "(\d+)(?:\.(\d+))?/.exec(text);
  if (!match) {
    return undefined;
  }

  const first = Number(match[1]);
  const second = Number(match[2] ?? 0);
  return first === 1 ? second : first;
}

/** The `java` command: `JAVA_HOME`'s when the variable is set, otherwise the one on the PATH. Pure. */
export function javaCommand(env) {
  const home = env["JAVA_HOME"];
  return home ? `${home.replace(/[\\/]+$/, "")}/bin/java` : "java";
}

/**
 * Where the native linter's release binary is, or the crate to build when it is missing. `crateDirectories` are the
 * candidates in order (the installed package, then the one next to this module); `hasFile` answers for a path.
 * Gives `{ binary }` for a built one, `{ buildCrate }` for the first crate whose manifest exists, or `{}`. Pure.
 */
export function kotlinBinary({ crateDirectories, hasFile, platform }) {
  const name = platform === "win32" ? "kotlin-lint.exe" : "kotlin-lint";
  const crates = crateDirectories.filter(directory => hasFile(path.join(directory, "Cargo.toml")));
  const built = crates.map(directory => path.join(directory, "target", "release", name)).find(file => hasFile(file));
  if (built) {
    return { binary: built };
  }

  return crates[0] ? { buildCrate: crates[0] } : {};
}

/**
 * The Kotlin steps for a repo that holds Kotlin, or none when `changedFiles` has no Kotlin file.
 * The native step runs `binary` once over every file (it parses each once and checks them in parallel), with the
 * preset directory and the consumer's own `detekt.yml` layered over it, its list in `KOTLIN_INPUT_FILE` (the runner
 * writes it first). detekt's type-bound rules are not ported (the real tool reports none without a classpath), so
 * no detekt jar runs. When `ktlint` (the jar path) and `java` are given, ONE optional fallback step runs ktlint
 * restricted to every rule `NATIVE_KTLINT_RULES` does not name, in batches that fit the command line; it never
 * formats, because the native fixer owns the safe fixes (`fixKotlinText`). Pure.
 */
export function kotlinSteps({ binary, java, ktlint, presetDirectory, consumerDetekt, projectFiles, changedFiles }) {
  const files = kotlinFiles(changedFiles ?? projectFiles);
  if (files.length === 0) {
    return [];
  }

  const nativeStep = {
    name: "kotlin-lint",
    command: [
      binary,
      "--config-dir",
      presetDirectory,
      ...(consumerDetekt ? ["--detekt-config", consumerDetekt] : []),
      `@${KOTLIN_INPUT_FILE}`
    ],
    argumentFile: {
      path: KOTLIN_INPUT_FILE,
      text: `${files.join("\n")}\n`
    },
    env: {},
    isDirect: true,
    reporter: "native",
    family: "kotlin",
    isGuarded: true,
    isParallel: false
  };
  if (!ktlint || !java) {
    return [nativeStep];
  }

  const head = [
    java,
    "-Xmx768m",
    "-XX:+UseSerialGC",
    "-jar",
    ktlint,
    `--editorconfig=${presetDirectory}/.editorconfig`,
    "--relative"
  ];
  return [
    nativeStep,
    {
      name: "ktlint",
      command: [...head, ...files],
      split: {
        head,
        files,
        tail: []
      },
      env: {},
      isDirect: true,
      reporter: "ktlint",
      family: "kotlin",
      isGuarded: true,
      isParallel: false,
      rules: {
        mode: "except",
        names: NATIVE_KTLINT_RULES
      }
    }
  ];
}

/**
 * What `avi12-lint` says when part of the Kotlin checking is unavailable: the native linter could not be built
 * (`buildError`, or `isBinaryMissing` when no crate was found either), or the optional ktlint fallback cannot run
 * (`javaMajor` undefined or too old, or `toolError` for a jar that could not be fetched). Pure.
 */
export function kotlinNotices({ isBinaryMissing, buildError, javaMajor, toolError }) {
  if (isBinaryMissing) {
    return ["avi12-lint: the kotlin-lint crate was not found in lint-config, so the Kotlin checks were skipped"];
  }

  if (buildError) {
    return [
      `avi12-lint: kotlin-lint could not be built (${buildError}), so the Kotlin checks were skipped; install cargo`
    ];
  }

  const isJavaTooOld = javaMajor === undefined || javaMajor < MINIMUM_JAVA_VERSION;
  if (isJavaTooOld) {
    const found = javaMajor === undefined ? "none was found" : `Java ${javaMajor} was found`;
    return [
      `avi12-lint: ktlint's rules not yet native (indent, wrapping, spacing) need Java ${MINIMUM_JAVA_VERSION} or newer (${found}), so they were skipped`
    ];
  }

  return toolError
    ? [`avi12-lint: ktlint could not be prepared (${toolError}), so the rules not yet native were skipped`]
    : [];
}
