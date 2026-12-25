import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import path from "node:path";

const MANIFEST = "Cargo.toml";
const LOCK_FILE = "Cargo.lock";
const SOURCE_DIRECTORY = "src";
const TARGET_DIRECTORY = "target";
const BUILD_PREFIX = "lint-";
/** Hexadecimal digits of the digest kept in a build folder's name: short, for the path limit of Windows. */
const DIGEST_LENGTH = 12;
const WORK_SUFFIX = ".work";
const CRATE_BINARY = "kotlin-lint";
const EXECUTABLE_MODE = 0o755;
/** How often a build is asked for again when its output was just being replaced, or its sources changed meanwhile. */
const BUILD_ATTEMPTS = 5;

function sourceFiles(crate) {
  const sources = readdirSync(path.join(crate, SOURCE_DIRECTORY), {
    recursive: true,
    withFileTypes: true
  })
    .filter(entry => entry.isFile())
    .map(entry => path.relative(crate, path.join(entry.parentPath, entry.name)).replaceAll("\\", "/"))
    .sort();
  return [MANIFEST, LOCK_FILE, ...sources].filter(file => existsSync(path.join(crate, file)));
}

/** A digest of what a crate is built from (its manifest, lock file and `src`), by content alone, never file times. */
export function crateDigest(crate) {
  const hash = createHash("sha256");
  for (const file of sourceFiles(crate)) {
    const content = readFileSync(path.join(crate, file));
    hash.update(`${file}\0${content.length}\0`).update(content);
  }

  return hash.digest("hex").slice(0, DIGEST_LENGTH);
}

/**
 * Where the native linter's release binary belongs. `crateDirectories` are the candidates in order (the installed
 * package, then the one next to this module); the first with a manifest counts. Every digest of the sources has its own
 * build folder, so a binary that exists was built from exactly these sources. Gives `{}` when there is no crate. Pure.
 */
export function kotlinBinary({ crateDirectories, hasFile, digestOf, platform }) {
  const crate = crateDirectories.find(directory => hasFile(path.join(directory, MANIFEST)));
  if (!crate) {
    return {};
  }

  const name = platform === "win32" ? `${CRATE_BINARY}.exe` : CRATE_BINARY;
  const buildDirectory = path.join(crate, TARGET_DIRECTORY, `${BUILD_PREFIX}${digestOf(crate)}`);
  return {
    crate,
    buildDirectory,
    binary: path.join(buildDirectory, name)
  };
}

/** Removes the finished builds of other sources; one that is still building, or whose binary runs, is left alone. */
function removeOldBuilds({ crate, buildDirectory, binary }) {
  const targetDirectory = path.join(crate, TARGET_DIRECTORY);
  const oldBuilds = readdirSync(targetDirectory)
    .filter(
      name => name.startsWith(BUILD_PREFIX) && !name.endsWith(WORK_SUFFIX) && name !== path.basename(buildDirectory)
    )
    .map(name => path.join(targetDirectory, name))
    .filter(directory => existsSync(path.join(directory, path.relative(buildDirectory, binary))));
  for (const directory of oldBuilds) {
    try {
      rmSync(directory, {
        recursive: true,
        force: true
      });
    } catch {
      // Windows keeps the file of a running program; the next build removes it
    }
  }
}

/**
 * Puts Cargo's output in place in one step, so a run never meets half a binary. Cargo links its output anew in every
 * run, even one with nothing to build, so the file can be gone for a moment: then this gives false.
 */
function publishBinary({ executable, binary }) {
  mkdirSync(path.dirname(binary), { recursive: true });
  const draft = `${binary}.${process.pid}`;
  try {
    writeFileSync(draft, readFileSync(executable), { mode: EXECUTABLE_MODE });
    renameSync(draft, binary);
    return true;
  } catch {
    rmSync(draft, { force: true });
    return existsSync(binary);
  }
}

/** The binary's path from Cargo's JSON messages: a build target set in the project's Cargo config or environment moves it. */
function builtExecutable(messages) {
  return messages
    .split("\n")
    .filter(line => line.startsWith("{"))
    .map(line => JSON.parse(line))
    .find(({ executable, target }) => executable && target.name === CRATE_BINARY)?.executable;
}

/**
 * Lets Cargo write the lock file it would write while building, as that is part of the digest: a missing or outdated one
 * would otherwise be built twice. A failure is left to the build to report.
 */
function settleLockFile(crate) {
  spawnSync("cargo", ["metadata", "--quiet", "--format-version=1", "--manifest-path", path.join(crate, MANIFEST)], {
    stdio: "ignore"
  });
}

/**
 * Where Cargo works for a build folder: its intermediate files are some hundred megabytes, which a project's
 * `node_modules` need not keep, so the folder holds the binary alone and this one is removed after it.
 */
function workDirectoryOf(buildDirectory) {
  return `${buildDirectory}${WORK_SUFFIX}`;
}

/** Builds the crate to `{ executable }`; `{ error }` says that cargo cannot start, and with `isBlocked` that it failed. */
function buildCrate({ crate, buildDirectory }) {
  const workDirectory = workDirectoryOf(buildDirectory);
  const { error, status, stdout, stderr } = spawnSync(
    "cargo",
    [
      "build",
      "--release",
      "--quiet",
      "--message-format=json-render-diagnostics",
      "--manifest-path",
      path.join(crate, MANIFEST),
      "--target-dir",
      workDirectory
    ],
    { encoding: "utf8" }
  );
  if (error) {
    return { error: error.message };
  }

  return status === 0
    ? { executable: builtExecutable(stdout) }
    : {
        error: stderr.split("\n").find(line => line.startsWith("error")) ?? "cargo failed",
        isBlocked: true
      };
}

/**
 * The native linter's binary, built with cargo only when there is none for the current sources. Runs that start at once
 * build into the same folder, where Cargo's own lock makes the later ones wait and find the work done. `{ isMissing }`
 * means no crate, `{ error }` that cargo cannot start, and `{ error, isBlocked }` that the build failed.
 */
export function prepareKotlinBinary({ crateDirectories, platform = process.platform }) {
  function locate() {
    return kotlinBinary({
      crateDirectories,
      hasFile: existsSync,
      digestOf: crateDigest,
      platform
    });
  }
  let located = locate();
  if (!located.crate) {
    return { isMissing: true };
  }

  if (!existsSync(located.binary)) {
    settleLockFile(located.crate);
    located = locate();
  }

  for (let attempt = 0; attempt < BUILD_ATTEMPTS; attempt += 1) {
    const { binary } = located;
    if (existsSync(binary)) {
      return { binary };
    }

    const { executable, ...failure } = buildCrate(located);
    // A run that finished first removed the folder this one was working in: its binary is the one wanted
    const isFinishedByAnother = Boolean(failure.error) && existsSync(binary);
    if (isFinishedByAnother) {
      return { binary };
    }

    if (failure.error) {
      return failure;
    }

    // An edit during the build makes this the build of other sources than its folder says
    const current = locate();
    const isSameSources = current.binary === binary;
    const isPublished =
      isSameSources &&
      publishBinary({
        executable,
        binary
      });
    if (isPublished) {
      try {
        rmSync(workDirectoryOf(located.buildDirectory), {
          recursive: true,
          force: true
        });
      } catch {
        // Windows keeps what a program of the build still holds; the next build removes it
      }

      removeOldBuilds(located);
      return { binary };
    }

    located = current;
  }

  return {
    error: `no finished build of ${located.crate} after ${BUILD_ATTEMPTS} attempts`,
    isBlocked: true
  };
}
