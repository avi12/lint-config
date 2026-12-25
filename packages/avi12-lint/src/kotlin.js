import path from "node:path";

import { isIgnoredPath, LANGUAGE_PATTERNS } from "./languages.js";

/** The preset package a consumer installs; `avi12-lint` reads its `.editorconfig` and `detekt.yml`. */
export const KOTLIN_PRESET_DIRECTORY = "node_modules/lint-config/packages/kotlin-config";

/** Where the native linter's input list is cached, under the repo's own `.verify` folder. */
const KOTLIN_CACHE_DIRECTORY = ".verify/kotlin-tools";

/** Where the native linter's input list is written: one path per line, read through its `@file` syntax. */
export const KOTLIN_INPUT_FILE = `${KOTLIN_CACHE_DIRECTORY}/kotlin-lint-input.txt`;

/** The crate of the native linter, inside an installed `lint-config`. */
export const KOTLIN_CRATE_DIRECTORY = "node_modules/lint-config/crates/kotlin-lint";

/** Kotlin scripts (`build.gradle.kts`) are files too; the linter holds them to ktlint's rules alone. */
export function kotlinFiles(candidates) {
  return candidates.filter(file => LANGUAGE_PATTERNS.kotlin.test(file) && !isIgnoredPath(file));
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
 * The Kotlin step for a repo that holds Kotlin, or none when `changedFiles` has no Kotlin file.
 * It runs `binary` once over every file (it parses each once and checks them in parallel), with the preset directory
 * and the consumer's own `detekt.yml` layered over it, its list in `KOTLIN_INPUT_FILE` (the runner writes it first).
 * No JVM runs: `crates/kotlin-lint/APPROX.md` says which ktlint and detekt rules are approximate or absent. Pure.
 */
export function kotlinSteps({ binary, presetDirectory, consumerDetekt, projectFiles, changedFiles }) {
  const files = kotlinFiles(changedFiles ?? projectFiles);
  if (files.length === 0) {
    return [];
  }

  return [
    {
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
    }
  ];
}

/**
 * What `avi12-lint` says when the Kotlin checks cannot run: the native linter's crate was not found
 * (`isBinaryMissing`), there is no cargo to build it (`buildError`), or cargo failed (`isBlocked`), which fails the run,
 * as a skipped check must not look like a clean one. Pure.
 */
export function kotlinNotices({ isBinaryMissing, buildError, isBlocked }) {
  if (isBinaryMissing) {
    return ["avi12-lint: the kotlin-lint crate was not found in lint-config, so the Kotlin checks were skipped"];
  }

  if (isBlocked) {
    return [`avi12-lint: kotlin-lint did not build (${buildError}), so the Kotlin checks failed`];
  }

  return buildError
    ? [`avi12-lint: kotlin-lint could not be built (${buildError}), so the Kotlin checks were skipped; install cargo`]
    : [];
}
