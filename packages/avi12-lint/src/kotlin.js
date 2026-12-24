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
 * linter does not port still reports, and a new ktlint rule is covered by default. Not ported in ktlint 1.8.0: the two
 * `trailing-comma-*` rules (the preset turns them off), `expression-operand-wrapping` (experimental), and
 * `condition-wrapping` and `discouraged-comment-location` (they report nothing themselves).
 */
export const NATIVE_KTLINT_RULES = [
  "annotation",
  "annotation-spacing",
  "argument-list-wrapping",
  "backing-property-naming",
  "binary-expression-wrapping",
  "blank-line-before-declaration",
  "blank-line-between-when-conditions",
  "chain-method-continuation",
  "chain-wrapping",
  "class-naming",
  "class-signature",
  "colon-spacing",
  "comma-spacing",
  "comment-spacing",
  "comment-wrapping",
  "context-receiver-list-wrapping",
  "context-receiver-wrapping",
  "curly-spacing",
  "dot-spacing",
  "double-colon-spacing",
  "enum-entry-name-case",
  "enum-wrapping",
  "filename",
  "final-newline",
  "fun-keyword-spacing",
  "function-expression-body",
  "function-literal",
  "function-naming",
  "function-return-type-spacing",
  "function-signature",
  "function-start-of-body-spacing",
  "function-type-modifier-spacing",
  "function-type-reference-spacing",
  "if-else-bracing",
  "if-else-wrapping",
  "import-ordering",
  "indent",
  "kdoc",
  "kdoc-wrapping",
  "keyword-spacing",
  "max-line-length",
  "mixed-condition-operators",
  "modifier-list-spacing",
  "modifier-order",
  "multiline-expression-wrapping",
  "multiline-if-else",
  "multiline-loop",
  "no-blank-line-before-rbrace",
  "no-blank-line-in-list",
  "no-blank-lines-in-chained-method-calls",
  "no-consecutive-blank-lines",
  "no-consecutive-comments",
  "no-empty-class-body",
  "no-empty-file",
  "no-empty-first-line-in-class-body",
  "no-empty-first-line-in-method-block",
  "no-line-break-after-else",
  "no-line-break-before-assignment",
  "no-multi-spaces",
  "no-semi",
  "no-single-line-block-comment",
  "no-trailing-spaces",
  "no-unit-return",
  "no-unused-imports",
  "no-wildcard-imports",
  "nullable-type-spacing",
  "op-spacing",
  "package-name",
  "parameter-list-spacing",
  "parameter-list-wrapping",
  "parameter-wrapping",
  "paren-spacing",
  "property-naming",
  "property-wrapping",
  "range-spacing",
  "spacing-around-angle-brackets",
  "spacing-between-declarations-with-annotations",
  "spacing-between-declarations-with-comments",
  "spacing-between-function-name-and-opening-parenthesis",
  "square-brackets-spacing",
  "string-template",
  "string-template-indent",
  "then-spacing",
  "try-catch-finally-spacing",
  "type-argument-comment",
  "type-argument-list-spacing",
  "type-parameter-comment",
  "type-parameter-list-spacing",
  "unary-op-spacing",
  "unnecessary-parentheses-before-trailing-lambda",
  "value-argument-comment",
  "value-parameter-comment",
  "when-entry-bracing",
  "wrapping"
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
 * writes it first). No detekt jar runs: the native linter has its rules, and judges seven of those that need types
 * (which fired in this gate, as it always gave detekt a classpath) by syntax alone; `crates/kotlin-lint/APPROX.md`
 * says what they miss. When `ktlint` (the jar path) and `java` are given, ONE optional fallback step runs ktlint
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
      `avi12-lint: ktlint's rules not yet native (such as trailing commas) need Java ${MINIMUM_JAVA_VERSION} or newer (${found}), so they were skipped`
    ];
  }

  return toolError
    ? [`avi12-lint: ktlint could not be prepared (${toolError}), so the rules not yet native were skipped`]
    : [];
}
