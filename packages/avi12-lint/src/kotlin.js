import { isIgnoredPath, LANGUAGE_PATTERNS } from "./languages.js";

/** The JVM flags both tools run with: a modest heap and the serial collector, the cheapest for a short run. */
export const KOTLIN_JVM_FLAGS = ["-Xmx768m", "-XX:+UseSerialGC"];

/** The preset package a consumer installs; `avi12-lint` reads its `.editorconfig`, `detekt.yml` and `tools.json`. */
export const KOTLIN_PRESET_DIRECTORY = "node_modules/lint-config/packages/kotlin-config";

/** Where the CLI jars are cached, under the repo's own `.verify` folder. */
export const KOTLIN_CACHE_DIRECTORY = ".verify/kotlin-tools";

/** Kotlin scripts (`build.gradle.kts`): detekt's type resolution crashes on them, so only ktlint reads them. */
const SCRIPT_PATTERN = /\.kts$/;

/** Where detekt's input list is written: one argument per line, read through the `@file` syntax. */
export const DETEKT_ARGUMENT_FILE = `${KOTLIN_CACHE_DIRECTORY}/detekt-input.args`;

/** The Java release ktlint 1.8 needs. */
export const MINIMUM_JAVA_VERSION = 17;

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

function javaArguments({ jar, tail }) {
  return [...KOTLIN_JVM_FLAGS, "-jar", jar, ...tail];
}

function isSource(file) {
  return !SCRIPT_PATTERN.test(file);
}

function kotlinFiles(candidates) {
  return candidates.filter(file => LANGUAGE_PATTERNS.kotlin.test(file) && !isIgnoredPath(file));
}

/**
 * The ktlint and detekt steps for a repo that holds Kotlin, or none when `changedFiles` has no Kotlin file.
 * `java` is the command, `tools` the jar paths `{ ktlint, detekt }`, `presetDirectory` the shared preset and
 * `consumerDetekt` the repo's own `detekt.yml` (layered over the preset, so it wins). ktlint checks, or formats with
 * `isFix`, and reads the preset's `.editorconfig` as its default; detekt never autocorrects and is given the
 * detekt jar as its classpath (unless `isTypeResolved` is false, which is faster), so the rules that need type
 * resolution run on the Kotlin standard library. Both are serial, so one JVM runs at a time. ktlint is given the files
 * in batches that fit the command line; detekt runs once, with its list in `argumentFile` (`{ path, text }`, which the
 * runner writes first), because type resolution only sees the files of its own run, so it reads every source of
 * `projectFiles` once any source changed. ktlint reads the `changedFiles` or else every `projectFiles` (the repo's own files, so ignored trees are never walked), minus build, dependency,
 * generated and vendored folders; with none the steps are skipped, and detekt is skipped when none is a source (a `.kts` script is not). Pure.
 */
export function kotlinSteps({
  java,
  tools,
  presetDirectory,
  consumerDetekt,
  projectFiles,
  changedFiles,
  isFix,
  isTypeResolved = true
}) {
  const files = kotlinFiles(changedFiles ?? projectFiles);
  const isSkipped = files.length === 0;
  if (isSkipped) {
    return [];
  }

  const ktlintHead = [
    java,
    ...javaArguments({
      jar: tools.ktlint,
      tail: [`--editorconfig=${presetDirectory}/.editorconfig`, "--relative", ...(isFix ? ["--format"] : [])]
    })
  ];
  const detektConfig = [`${presetDirectory}/detekt.yml`, ...(consumerDetekt ? [consumerDetekt] : [])].join(",");
  const detektHead = [
    java,
    ...javaArguments({
      jar: tools.detekt,
      tail: [
        "--parallel",
        "--build-upon-default-config",
        "--config",
        detektConfig,
        ...(isTypeResolved ? ["--classpath", tools.detekt] : []),
        `@${DETEKT_ARGUMENT_FILE}`
      ]
    })
  ];
  // Without a changed source there is nothing for detekt to say, and it crashes on an empty input list
  const hasSource = files.some(isSource);
  const detektFiles = [...new Set([...files, ...kotlinFiles(projectFiles)])].filter(isSource);
  const steps = [
    {
      name: "ktlint",
      command: [...ktlintHead, ...files],
      split: {
        head: ktlintHead,
        files,
        tail: []
      },
      env: {},
      isDirect: true,
      reporter: "ktlint",
      family: "kotlin",
      isGuarded: true,
      isParallel: false
    },
    {
      name: "detekt",
      command: detektHead,
      argumentFile: {
        path: DETEKT_ARGUMENT_FILE,
        text: `--input\n${detektFiles.join(",")}\n`
      },
      env: {},
      isDirect: true,
      reporter: "detekt",
      family: "kotlin",
      isGuarded: true,
      isParallel: false
    }
  ];
  return hasSource ? steps : steps.filter(step => step.name !== "detekt");
}

/**
 * What `avi12-lint` says when Kotlin cannot be checked: no Java 17 or newer (`javaMajor` undefined or too old), or a
 * jar that could not be fetched (`toolError`). Pure.
 */
export function kotlinNotices({ javaMajor, toolError }) {
  const isJavaTooOld = javaMajor === undefined || javaMajor < MINIMUM_JAVA_VERSION;
  if (isJavaTooOld) {
    const found = javaMajor === undefined ? "none was found" : `Java ${javaMajor} was found`;
    return [
      `avi12-lint: ktlint and detekt need Java ${MINIMUM_JAVA_VERSION} or newer (${found} on the PATH or in JAVA_HOME), so the Kotlin checks were skipped; install a JRE`
    ];
  }

  return toolError
    ? [`avi12-lint: the Kotlin tools could not be prepared (${toolError}), so ktlint and detekt were skipped`]
    : [];
}
